//! Загружает стратегии и проверяет нужные им файлы до запуска winws.
use super::Strategy;
#[cfg(test)]
use super::strategy_parser::parse_bat_args;
use super::strategy_parser::{game_ports, parse_strategy, strategy_sort_key};
use anyhow::{Context as _, Result, bail};
use std::{fs, path::Path};

/// Убедиться, что пользовательские списки присутствуют
pub fn ensure_user_lists(lists_dir: &Path) -> Result<()> {
    fs::create_dir_all(lists_dir)?;
    let files = [
        ("ipset-exclude-user.txt", "203.0.113.113/32\r\n"),
        (
            "list-general-user.txt",
            "# Пользовательский список доменов\r\ndomain.example.abc\r\n",
        ),
        (
            "list-exclude-user.txt",
            "# Исключения доменов\r\ndomain.example.abc\r\n",
        ),
    ];
    for (name, default_content) in files {
        let path = lists_dir.join(name);
        if !path.exists() {
            fs::write(&path, default_content)?;
        }
    }
    Ok(())
}

/// Парсинг всех доступных стратегий (.bat файлов) из каталога zapret
pub fn load_strategies(zapret_dir: &Path) -> Result<Vec<Strategy>> {
    let mut strategies = Vec::new();
    let entries = fs::read_dir(zapret_dir)
        .with_context(|| format!("Не удалось прочитать каталог {}", zapret_dir.display()))?;

    let bin_dir = zapret_dir.join("bin");
    let lists_dir = zapret_dir.join("lists");

    let bin_str = format!("{}\\", bin_dir.display());
    let lists_str = format!("{}\\", lists_dir.display());
    let lua = format!("{}\\", zapret_dir.join("lua").display());
    let ws = fs::read_to_string(zapret_dir.join("utils/youtube_ws.enabled"))
        .unwrap_or_else(|_| "mode=ws-disorder".into())
        .to_ascii_lowercase();
    let mode = ws
        .lines()
        .filter_map(|line| line.trim().strip_prefix("mode="))
        .next_back()
        .unwrap_or("disabled");
    let game = game_ports(
        &fs::read_to_string(zapret_dir.join("utils/game_filter.enabled")).unwrap_or_default(),
    );

    for entry in entries.flatten() {
        let path = entry.path();
        if !path
            .extension()
            .is_some_and(|e| e.eq_ignore_ascii_case("bat"))
        {
            continue;
        }

        let file_name = entry.file_name().to_string_lossy().to_string();
        if file_name.eq_ignore_ascii_case("service.bat") {
            continue;
        }

        let name = path
            .file_stem()
            .unwrap_or_default()
            .to_string_lossy()
            .to_string();

        if let Ok(content) = fs::read_to_string(&path)
            && let Some((engine, raw_args)) = parse_strategy(
                &content,
                &bin_str,
                &lists_str,
                (&game.0, &game.1),
                &lua,
                mode,
            )
        {
            strategies.push(Strategy {
                name,
                file_name,
                engine,
                raw_args,
            });
        }
    }

    // Сортировка: general первая, затем ALT по возрастанию, затем FAKE TLS, затем SIMPLE FAKE, затем EXP
    strategies.sort_by_key(|a| strategy_sort_key(&a.name));

    Ok(strategies)
}

pub(super) fn validate_args(args: &str) -> Result<()> {
    if args.is_empty() || args.contains('%') {
        bail!("Стратегия пуста или содержит неизвестные переменные BAT");
    }
    // --lua-init="..." задаёт код, а --lua-init=@"..." ссылается на файл.
    let mut previous = "";
    for (index, part) in args.split('"').enumerate() {
        if index % 2 == 0 {
            previous = part;
        } else if !previous.ends_with("--name=")
            && !previous.ends_with("--lua-init=")
            && !Path::new(part).is_file()
        {
            bail!("Не найден файл стратегии: {part}");
        }
    }
    if !args.matches('"').count().is_multiple_of(2) {
        bail!("Незакрытая кавычка в стратегии");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_load_strategies() {
        let zapret_dir = Path::new("../../runtime/zapret");
        if zapret_dir.exists() {
            let strats = load_strategies(zapret_dir).expect("Failed to load strategies");
            assert!(!strats.is_empty(), "Strategies should not be empty");
            assert_eq!(strats[0].name, "general");
            assert!(strats[0].raw_args.contains("--wf-tcp"));
        }
    }

    /// Отдаёт каждую стратегию настоящему winws с `--dry-run`: он проверяет аргументы
    /// и выходит, не трогая сеть. winws требует прав администратора даже для этого,
    /// поэтому тест запускается вручную из терминала администратора:
    /// `ZUI_ZAPRET_DIR=… cargo test -- --ignored winws_accepts`.
    #[cfg(windows)]
    #[test]
    #[ignore]
    fn winws_accepts_every_strategy() {
        use std::os::windows::process::CommandExt;
        let dir = std::path::PathBuf::from(std::env::var_os("ZUI_ZAPRET_DIR").unwrap());
        let bin = dir.join("bin");
        ensure_user_lists(&dir.join("lists")).unwrap();
        for strategy in load_strategies(&dir).unwrap() {
            let output = std::process::Command::new(bin.join(strategy.engine.executable()))
                .current_dir(&bin)
                .raw_arg("--dry-run")
                .raw_arg(&strategy.raw_args)
                .output()
                .unwrap();
            assert!(
                output.status.success(),
                "{}: {}",
                strategy.file_name,
                String::from_utf8_lossy(&output.stderr)
            );
        }
    }

    #[test]
    fn parser_ignores_comments_and_preserves_unicode_and_spaces() {
        let content = "rem winws.exe --wrong\nstart \"Тест\" \"%bin%winws.exe\" --wf-tcp=443 ^\n --hostlist=\"%lists%list.txt\"\necho ignored";
        assert_eq!(
            parse_bat_args(content, "C:\\Путь с пробелом\\", "C:\\списки\\").unwrap(),
            "--wf-tcp=443 --hostlist=\"C:\\списки\\list.txt\""
        );
    }

    #[test]
    fn parser_handles_unquoted_executable_and_empty_command() {
        assert_eq!(
            parse_bat_args("winws.exe --filter-tcp=%GameFilterTCP%", "", "").unwrap(),
            "--filter-tcp=12"
        );
        assert!(parse_bat_args("winws.exe\"", "", "").is_none());
        assert!(validate_args("--hostlist=%UNKNOWN%").is_err());
    }
}
