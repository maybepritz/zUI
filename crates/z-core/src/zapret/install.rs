mod archive;

use crate::download::{self, Source};
use crate::install_progress::{InstallProgress, InstallStage};
use archive::{extract_zip, move_into_place};
use std::{fs, path::Path};

use anyhow::{Context, Result, bail};
use serde_json::Value;

const SOURCE: Source = Source {
    api_url: "https://api.github.com/repos/Flowseal/zapret-discord-youtube/releases/latest",
    download_prefix: "https://github.com/Flowseal/zapret-discord-youtube/releases/download/",
    releases_url: "https://github.com/Flowseal/zapret-discord-youtube/releases/latest",
    magic: *b"PK",
    max_size: 10 * 1024 * 1024,
};

const MAX_UNPACKED: u64 = 20 * 1024 * 1024;
const MAX_ENTRIES: usize = 1000;

const REQUIRED: [&str; 3] = [
    "bin/WinDivert.dll",
    "bin/WinDivert64.sys",
    "bin/cygwin1.dll",
];
const USER_FILES: [&str; 5] = [
    "lists/ipset-exclude-user.txt",
    "lists/list-general-user.txt",
    "lists/list-exclude-user.txt",
    "utils/game_filter.enabled",
    "utils/youtube_ws.enabled",
];

pub fn is_installed(dir: &Path) -> bool {
    REQUIRED.iter().all(|f| dir.join(f).is_file())
        && [super::Engine::Winws, super::Engine::Winws2]
            .into_iter()
            .any(|engine| dir.join("bin").join(engine.executable()).is_file())
}

fn validate_install(dir: &Path) -> Result<()> {
    if !is_installed(dir) {
        bail!(
            "Неполный архив Zapret: нужны winws.exe или winws2.exe, WinDivert.dll, WinDivert64.sys и cygwin1.dll в bin"
        );
    }
    super::ensure_user_lists(&dir.join("lists"))?;
    let strategies = super::load_strategies(dir)?;
    if strategies.is_empty() {
        bail!("Нет совместимых стратегий Zapret");
    }
    for strategy in strategies {
        let exe = strategy.engine.executable();
        if !dir.join("bin").join(exe).is_file() {
            bail!("Для {} требуется {exe}", strategy.file_name);
        }
        super::strategies::validate_args(&strategy.raw_args)
            .with_context(|| format!("Ошибка стратегии {}", strategy.file_name))?;
    }
    Ok(())
}

pub fn installed_version(dir: &Path) -> Option<String> {
    fs::read_to_string(dir.join(".version"))
        .ok()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
}

pub fn install(dir: &Path, log: &dyn Fn(&str)) -> Result<String> {
    install_with_progress(dir, log, &InstallProgress::default())
}

pub fn update(dir: &Path, log: &dyn Fn(&str)) -> Result<String> {
    update_with_progress(dir, log, &InstallProgress::default())
}

pub fn install_with_progress(
    dir: &Path,
    log: &dyn Fn(&str),
    progress: &InstallProgress,
) -> Result<String> {
    install_inner(dir, log, false, progress)
}

pub fn update_with_progress(
    dir: &Path,
    log: &dyn Fn(&str),
    progress: &InstallProgress,
) -> Result<String> {
    install_inner(dir, log, true, progress)
}

fn install_inner(
    dir: &Path,
    log: &dyn Fn(&str),
    upgrade: bool,
    progress: &InstallProgress,
) -> Result<String> {
    if !upgrade && is_installed(dir) {
        bail!("Zapret уже установлен");
    }
    let root = dir.parent().context("Некорректный путь установки")?;
    fs::create_dir_all(root)?;

    let part = root.join("zapret.zip.part");
    let staging = root.join(".zapret-installing");

    // Остатки прерванной установки (сбой питания, снятый процесс) иначе блокировали бы
    // все следующие попытки. Одновременной установки не бывает: её исключают
    // единственный экземпляр zUI и одна задача установки в контроллере.
    let _ = fs::remove_file(&part);
    if staging.exists() {
        fs::remove_dir_all(&staging).with_context(|| {
            format!(
                "Не удалось убрать каталог прошлой установки {}",
                staging.display()
            )
        })?;
    }

    let tag = download::fetch_latest_with_progress(&SOURCE, pick_archive, &part, log, progress)?;

    progress.stage(InstallStage::Installing);
    log("Распаковка...");
    if let Err(error) = fs::create_dir(&staging) {
        let _ = fs::remove_file(&part);
        return Err(error).context(
            "Не удалось создать временный каталог. Возможно, установка уже идёт или остался каталог .zapret-installing (удалите его вручную)",
        );
    }
    let result: Result<()> = (|| {
        extract_zip(&part, &staging)?;
        archive::copy_user_files(&staging, dir)?;
        validate_install(&staging)?;
        fs::write(staging.join(".version"), &tag)?;
        move_into_place(&staging, dir)
    })();

    let _ = fs::remove_file(&part);
    if result.is_err() {
        let _ = fs::remove_dir_all(&staging);
    }
    result?;
    archive::prune_backups(root);
    Ok(tag)
}

fn pick_archive(assets: &[Value]) -> Option<&Value> {
    let named = |a: &Value, f: fn(&str) -> bool| {
        a["name"]
            .as_str()
            .is_some_and(|n| f(&n.to_ascii_lowercase()))
    };
    let is_zip = |a: &&Value| named(a, |n| n.ends_with(".zip"));
    assets
        .iter()
        .filter(is_zip)
        .find(|a| named(a, |n| n.starts_with("zapret-discord-youtube")))
        .or_else(|| assets.iter().find(is_zip))
}

pub fn update_available(dir: &Path) -> Result<Option<String>> {
    if !is_installed(dir) {
        return Ok(None);
    }
    let latest = download::latest_tag(SOURCE.api_url)?;
    let same = installed_version(dir)
        .is_some_and(|cur| cur.trim_start_matches('v') == latest.trim_start_matches('v'));
    Ok((!same).then_some(latest))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn upgrade_from_legacy_preserves_settings_and_validates_lua() {
        let root = std::env::temp_dir().join(format!("zui upgrade {}", std::process::id()));
        fs::create_dir(&root).unwrap();
        let old = root.join("zapret");
        let new = root.join("staging");
        for dir in [&old, &new] {
            fs::create_dir_all(dir.join("bin")).unwrap();
            for file in REQUIRED {
                fs::write(dir.join(file), []).unwrap();
            }
        }
        fs::write(old.join("bin/winws.exe"), []).unwrap();
        fs::write(old.join("general.bat"), "winws.exe --wf-tcp=443").unwrap();
        fs::write(old.join(".version"), "1.10.4").unwrap();
        validate_install(&old).unwrap();
        fs::write(old.join(USER_FILES[0]), "custom").unwrap();
        fs::create_dir(old.join("utils")).unwrap();
        fs::write(old.join("utils/youtube_ws.enabled"), "mode=disabled").unwrap();
        if let Some(zip) = std::env::var_os("ZUI_TEST_RELEASE_ZIP") {
            extract_zip(Path::new(&zip), &new).unwrap();
        } else {
            fs::write(new.join("bin/winws2.exe"), []).unwrap();
            fs::write(
                new.join("general.bat"),
                r#"winws2.exe --name="Domain Quic" --lua-init=@"%LUA%blobs.lua""#,
            )
            .unwrap();
            assert!(validate_install(&new).is_err());
            assert_eq!(installed_version(&old).as_deref(), Some("1.10.4"));
            fs::create_dir(new.join("lua")).unwrap();
            fs::write(new.join("lua/blobs.lua"), []).unwrap();
        }
        archive::copy_user_files(&new, &old).unwrap();
        validate_install(&new).unwrap();
        fs::write(new.join(".version"), "2.0.0").unwrap();
        move_into_place(&new, &old).unwrap();
        validate_install(&old).unwrap();
        assert_eq!(installed_version(&old).as_deref(), Some("2.0.0"));
        assert_eq!(
            fs::read_to_string(old.join(USER_FILES[0])).unwrap(),
            "custom"
        );
        assert_eq!(
            fs::read_to_string(old.join("utils/youtube_ws.enabled")).unwrap(),
            "mode=disabled"
        );
        fs::remove_dir_all(root).unwrap();
    }
}
