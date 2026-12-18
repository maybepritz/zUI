use super::job::{Job, JobPoll};
use std::{
    collections::VecDeque,
    time::{Duration, Instant},
};
use z_core::{
    recovery::FailureTracker,
    services::{self, CheckBatch, TelegramTarget},
};

pub struct ServicesController {
    job: Job<(u64, Result<CheckBatch, String>)>,
    generation: u64,
    pub result: Option<CheckBatch>,
    /// Проверки за последний час для живого графика на главной. Только в памяти:
    /// после перезапуска час начинается заново, суточная история лежит в `Health`.
    recent: VecDeque<CheckBatch>,
    pub error: Option<String>,
    tracker: FailureTracker,
    next_check: Instant,
    pub degraded: bool,
    /// Процесс winws, для которого собраны текущие результаты.
    watched_pid: Option<u32>,
    telegram_running: bool,
}

/// Сколько ждать после запуска winws, прежде чем проверять: WinDivert поднимается не сразу,
/// а проверка в первую же секунду показала бы ложный сбой.
const SETTLE: Duration = Duration::from_secs(3);
/// Обычный интервал между проверками.
const INTERVAL: Duration = Duration::from_secs(60);

impl ServicesController {
    pub fn new() -> Self {
        Self {
            job: Job::new(),
            generation: 0,
            result: None,
            recent: VecDeque::new(),
            error: None,
            tracker: FailureTracker::default(),
            next_check: Instant::now(),
            degraded: false,
            watched_pid: None,
            telegram_running: false,
        }
    }

    /// Следит за процессом winws. Новый процесс — это новая стратегия или перезапуск:
    /// старые результаты к нему не относятся, и первая проверка идёт через пару секунд,
    /// а не через минуту. Остановка обхода результаты не сбрасывает: по ним видно,
    /// открываются ли сервисы без обхода.
    pub fn follow(&mut self, pid: Option<u32>) {
        if pid == self.watched_pid {
            return;
        }
        self.watched_pid = pid;
        if pid.is_some() {
            self.reset();
        }
    }

    pub fn busy(&self) -> bool {
        self.job.busy()
    }

    /// Telegram-прокси включили: его первая проверка тоже через пару секунд.
    pub fn follow_telegram(&mut self, running: bool) {
        if running && !self.telegram_running {
            self.next_check = self.next_check.min(Instant::now() + SETTLE);
        }
        self.telegram_running = running;
    }

    pub fn check(&mut self, ids: &[String], telegram: Option<TelegramTarget>) {
        if self.busy() || (ids.is_empty() && telegram.is_none()) {
            return;
        }
        let ids = ids.to_vec();
        let generation = self.generation;
        self.error = None;
        self.next_check = Instant::now() + INTERVAL;
        self.job.spawn(move || {
            (
                generation,
                services::check(&ids, telegram).map_err(|e| format!("{e:#}")),
            )
        });
    }

    /// Возвращает `true`, когда пришёл новый результат проверки.
    pub fn poll(
        &mut self,
        ids: &[String],
        telegram: Option<TelegramTarget>,
        enabled: bool,
    ) -> bool {
        let mut fresh = false;
        match self.job.poll() {
            JobPoll::Done((generation, _)) if generation != self.generation => {}
            JobPoll::Done((_, Ok(result))) => {
                self.degraded = self.tracker.observe(&result);
                remember(&mut self.recent, result.clone());
                self.result = Some(result);
                fresh = true;
            }
            JobPoll::Done((_, Err(error))) => {
                self.error = Some(error);
                self.degraded = false;
            }
            JobPoll::Lost => {
                self.error = Some(crate::i18n::tr("services-interrupted"));
                self.degraded = false;
            }
            JobPoll::Pending => {}
        }
        if enabled && Instant::now() >= self.next_check {
            self.check(ids, telegram);
        }
        fresh
    }

    /// Забывает результаты и проверяет заново через [`SETTLE`]. Проверка, которая
    /// ещё идёт, относится к прошлому состоянию: её результат будет отброшен.
    pub fn reset(&mut self) {
        self.generation = self.generation.wrapping_add(1);
        self.tracker = FailureTracker::default();
        self.degraded = false;
        self.result = None;
        self.error = None;
        self.next_check = Instant::now() + SETTLE;
    }
}

/// Сколько секунд проверок хранится для живого графика.
const RECENT_SECONDS: u64 = 60 * 60;

fn remember(recent: &mut VecDeque<CheckBatch>, batch: CheckBatch) {
    let oldest = batch.checked_at.saturating_sub(RECENT_SECONDS);
    while recent.front().is_some_and(|old| old.checked_at < oldest) {
        recent.pop_front();
    }
    recent.push_back(batch);
}

impl ServicesController {
    /// Точки одного сервиса за последний час: время проверки и задержка,
    /// `None` — сервис не открылся при успешной контрольной проверке.
    pub fn recent_points(&self, id: &str) -> Vec<(u64, Option<u64>)> {
        self.recent
            .iter()
            .filter_map(|batch| {
                let check = batch.history_checks().find(|check| check.id == id)?;
                let latency = check.availability.connected().then_some(check.latency_ms);
                Some((batch.checked_at, latency))
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use z_core::services::{Availability, Check};

    fn batch(at: u64, availability: Availability, internet: bool) -> CheckBatch {
        CheckBatch {
            checks: vec![Check {
                id: "youtube".into(),
                availability,
                latency_ms: 40,
                via_vpn: false,
            }],
            internet_available: internet,
            checked_at: at,
            vpn: Default::default(),
            telegram_client: None,
        }
    }

    #[test]
    fn new_winws_process_drops_old_result_and_checks_soon() {
        let mut controller = ServicesController::new();
        controller.follow(Some(1));
        controller.result = Some(batch(10, Availability::Reachable, true));
        controller.next_check = Instant::now() + INTERVAL;

        // Тот же процесс: ничего не меняется.
        controller.follow(Some(1));
        assert!(controller.result.is_some());

        // Смена стратегии перезапускает winws с новым PID.
        let generation = controller.generation;
        controller.follow(Some(2));
        assert!(controller.result.is_none());
        assert_ne!(controller.generation, generation);
        assert!(controller.next_check <= Instant::now() + SETTLE);
    }

    #[test]
    fn telegram_proxy_start_brings_the_check_closer() {
        let mut controller = ServicesController::new();
        controller.next_check = Instant::now() + INTERVAL;
        controller.follow_telegram(false);
        assert!(controller.next_check > Instant::now() + SETTLE);
        controller.follow_telegram(true);
        assert!(controller.next_check <= Instant::now() + SETTLE);
        // Прокси работает и дальше: интервал не сбивается на каждом опросе.
        controller.next_check = Instant::now() + INTERVAL;
        controller.follow_telegram(true);
        assert!(controller.next_check > Instant::now() + SETTLE);
    }

    #[test]
    fn stopping_winws_keeps_the_last_result() {
        let mut controller = ServicesController::new();
        controller.follow(Some(1));
        controller.result = Some(batch(10, Availability::Reachable, true));
        controller.follow(None);
        assert!(controller.result.is_some());
        // Включили снова: новый процесс, результаты собираются заново.
        controller.follow(Some(3));
        assert!(controller.result.is_none());
    }

    #[test]
    fn recent_checks_keep_only_the_last_hour() {
        let mut controller = ServicesController::new();
        for at in [100, 1_000, 3_800] {
            remember(
                &mut controller.recent,
                batch(at, Availability::Reachable, true),
            );
        }
        let times: Vec<u64> = controller
            .recent_points("youtube")
            .iter()
            .map(|(at, _)| *at)
            .collect();
        assert_eq!(times, [1_000, 3_800]);
    }

    #[test]
    fn live_chart_keeps_successes_when_control_is_unreachable() {
        let mut controller = ServicesController::new();
        for at in [10, 70] {
            remember(
                &mut controller.recent,
                batch(at, Availability::Reachable, false),
            );
        }
        assert_eq!(
            controller.recent_points("youtube"),
            [(10, Some(40)), (70, Some(40))]
        );
    }

    #[test]
    fn failed_check_is_a_gap_and_offline_check_is_skipped() {
        let mut controller = ServicesController::new();
        remember(
            &mut controller.recent,
            batch(10, Availability::Reachable, true),
        );
        remember(
            &mut controller.recent,
            batch(70, Availability::NetworkError, true),
        );
        remember(
            &mut controller.recent,
            batch(130, Availability::NetworkError, false),
        );
        remember(
            &mut controller.recent,
            batch(190, Availability::Http(403), true),
        );
        assert_eq!(
            controller.recent_points("youtube"),
            [(10, Some(40)), (70, None), (190, Some(40))]
        );
        assert!(controller.recent_points("discord").is_empty());
    }
}
