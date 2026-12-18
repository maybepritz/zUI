pub(crate) fn strategy_sort_key(name: &str) -> (u8, usize, String) {
    if name == "general" {
        return (0, 0, name.to_string());
    }
    if name.starts_with("general (ALT") {
        // достаём номер, если он есть
        let num_part = name
            .trim_start_matches("general (ALT")
            .trim_end_matches(')');
        let num: usize = num_part.parse().unwrap_or(1);
        return (1, num, name.to_string());
    }
    if name.starts_with("general (FAKE TLS") {
        return (2, 0, name.to_string());
    }
    if name.starts_with("general (SIMPLE FAKE") {
        return (3, 0, name.to_string());
    }
    if name.starts_with("general (EXP") {
        return (4, 0, name.to_string());
    }
    (5, 0, name.to_string())
}

#[cfg(test)]
pub(crate) fn parse_bat_args(content: &str, bin_str: &str, lists_str: &str) -> Option<String> {
    parse_with_game_filter(content, bin_str, lists_str, ("12", "12"))
}

#[cfg(test)]
fn parse_with_game_filter(
    content: &str,
    bin: &str,
    lists: &str,
    ports: (&str, &str),
) -> Option<String> {
    parse_strategy(content, bin, lists, ports, "", "disabled").map(|(_, args)| args)
}

use super::Engine;

// Flowseal 2.0.0 service.bat: expand only the supported modes, never execute BAT.
fn youtube_ws(mode: &str, lua: &str) -> (String, String) {
    let (actions, extra) = match mode {
        "ws-fake" => (
            "--lua-desync=fake:blob=gz:tcp_seq=-10000:tcp_ack=-66000:ip_id=zero:repeats=5 --lua-desync=multidisorder:pos=1,midsld:ip_id=zero",
            " --blob=gz:0x00000000",
        ),
        "ws-disorder" => ("--lua-desync=multidisorder:pos=1,midsld-1:ip_id=zero", ""),
        "ws-disorder2" => (
            "--lua-desync=multidisorder:pos=1,sld+2,midsld+2,endhost-3:ip_id=zero",
            "",
        ),
        _ => return Default::default(),
    };
    let options = format!(
        r#"--wf-tcp-empty=1 --ipcache-hostname=1 --lua-init=@"{lua}wssize-compensate.lua" --lua-init=@"{lua}wssize-retry.lua"{extra}"#
    );
    let profile = format!(
        "--name=GooglevideoWS --filter-tcp=443 --hostlist-domains=googlevideo.com --payload=all --in-range=-s1 --lua-desync=wssize_first_retry --lua-desync=wssize_compensate --in-range=x --lua-desync=wssize:wsize=1:scale=1 --payload=tls_client_hello {actions} --new"
    );
    (options, profile)
}

pub(crate) fn parse_strategy(
    content: &str,
    bin_str: &str,
    lists_str: &str,
    ports: (&str, &str),
    lua: &str,
    mode: &str,
) -> Option<(Engine, String)> {
    let (command, engine, offset) = content.lines().find_map(|line| {
        let lower = line.to_ascii_lowercase();
        if lower.trim_start().starts_with("rem ") || lower.trim_start().starts_with("::") {
            return None;
        }
        [Engine::Winws, Engine::Winws2]
            .into_iter()
            .find_map(|engine| {
                let exe = engine.executable();
                let start = lower.find(exe)?;
                let end = start + exe.len();
                let prefix = &lower[..start];
                if !prefix.is_empty() && !prefix.ends_with([' ', '\t', '"', '\\', '/', '%']) {
                    return None;
                }
                lower[end..]
                    .starts_with(['"', ' ', '\t'])
                    .then_some((line, engine, end))
            })
    })?;
    let start = content.find(command)? + offset;
    let remainder = content[start..]
        .strip_prefix('"')
        .unwrap_or(&content[start..]);
    let mut parts = Vec::new();

    for line in remainder.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }

        if let Some(without_caret) = trimmed.strip_suffix('^') {
            parts.push(without_caret.trim());
        } else {
            parts.push(trimmed);
            break; // Команда завершилась строкой без символа продолжения '^'
        }
    }

    if parts.is_empty() {
        return None;
    }

    let mut full = parts.join(" ");

    // Замена переменных путей и фильтров
    let (options, profile) = youtube_ws(mode, lua);
    for (key, value) in [
        ("%lua%", lua),
        ("%youtubewsoptions%", options.as_str()),
        ("%youtubewsprofile%", profile.as_str()),
        ("%bin%", bin_str),
        ("%lists%", lists_str),
        ("%gamefiltertcp%", ports.0),
        ("%gamefilterudp%", ports.1),
        ("%gamefilter%", ports.0),
    ] {
        let indices: Vec<usize> = full
            .to_ascii_lowercase()
            .match_indices(key)
            .map(|(index, _)| index)
            .collect();
        for index in indices.into_iter().rev() {
            full.replace_range(index..index + key.len(), value);
        }
    }

    // Удаление возможных остаточных одиночных символов '^'
    full = full.replace(" ^ ", " ");
    let full = unescape_carets(&full);

    let full = full.trim();
    if full.is_empty() {
        None
    } else {
        Some((engine, full.to_string()))
    }
}

/// Снимает экранирование `^`, как это делает cmd.exe: вне кавычек `^X` — это `X`,
/// внутри кавычек `^` остаётся буквой. Flowseal пишет `--dpi-desync-fake-tls=^!`,
/// и winws должен получить `!` (стандартный фейк TLS), иначе он ищет файл `^!` и падает.
fn unescape_carets(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut quoted = false;
    let mut chars = text.chars();
    while let Some(c) = chars.next() {
        match c {
            '"' => {
                quoted = !quoted;
                out.push(c);
            }
            '^' if !quoted => {
                if let Some(next) = chars.next() {
                    out.push(next);
                }
            }
            _ => out.push(c),
        }
    }
    out
}

pub(crate) fn game_ports(content: &str) -> (String, String) {
    let mut mode = "disabled".to_string();
    let mut tcp = "1024-65535".to_string();
    let mut udp = tcp.clone();
    for line in content.lines() {
        let (key, value) = line.trim().split_once('=').unwrap_or((line.trim(), ""));
        match key.to_ascii_lowercase().as_str() {
            "mode" => mode = value.trim().to_ascii_lowercase(),
            "all" => mode = "all".into(),
            "tcp" if value.is_empty() => mode = "tcp".into(),
            "udp" if value.is_empty() => mode = "udp".into(),
            "tcp" if valid_ports(value) => tcp = value.trim().into(),
            "udp" if valid_ports(value) => udp = value.trim().into(),
            _ => {}
        }
    }
    (
        if mode == "all" || mode == "tcp" {
            tcp
        } else {
            "12".into()
        },
        if mode == "all" || mode == "udp" {
            udp
        } else {
            "12".into()
        },
    )
}

fn valid_ports(value: &str) -> bool {
    !value.trim().is_empty()
        && value.trim().split(',').all(|range| {
            let (start, end) = range.split_once('-').unwrap_or((range, range));
            matches!((start.parse::<u16>(), end.parse::<u16>()), (Ok(a), Ok(b)) if a > 0 && a <= b)
        })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn continuation_comments_unicode_and_case() {
        let script = "rem winws.exe --wrong\nstart \"İ Тест\" \"%bin%WINWS.EXE\" --wf-tcp=443 ^\n --hostlist=\"%lists%list.txt\"\necho ignored";
        assert_eq!(
            parse_bat_args(script, "C:\\Путь с пробелом\\", "C:\\списки\\").unwrap(),
            "--wf-tcp=443 --hostlist=\"C:\\списки\\list.txt\""
        );
    }
    #[test]
    fn unquoted_and_empty() {
        assert_eq!(
            parse_bat_args("winws.exe --filter-tcp=%GameFilterTCP%", "", "").unwrap(),
            "--filter-tcp=12"
        );
        assert!(parse_bat_args("winws.exe\"", "", "").is_none());
        assert!(parse_bat_args("rem winws.exe --wrong", "", "").is_none());
    }
    #[test]
    fn carets_are_unescaped_outside_quotes() {
        // Строка, которая кончается на `^`, продолжается на следующей, поэтому `^^`
        // проверяется в середине.
        let script =
            "winws.exe --dpi-desync-fake-tls=^! --new ^\n --hostlist=\"%lists%a^b.txt\" --x=^^ --y";
        assert_eq!(
            parse_bat_args(script, "", "C:\\l\\").unwrap(),
            "--dpi-desync-fake-tls=! --new --hostlist=\"C:\\l\\a^b.txt\" --x=^ --y"
        );
    }

    #[test]
    fn game_modes_and_invalid_ports() {
        assert_eq!(game_ports(""), ("12".into(), "12".into()));
        assert_eq!(
            game_ports("mode=udp\nudp=2000-3000"),
            ("12".into(), "2000-3000".into())
        );
        assert_eq!(
            game_ports("mode=all\ntcp=443\nudp=99999"),
            ("443".into(), "1024-65535".into())
        );
        assert!(!valid_ports("0"));
        assert!(!valid_ports("500-100"));
        assert_eq!(
            parse_with_game_filter(
                "winws.exe --wf-tcp=%gamefiltertcp% --wf-udp=%gamefilterudp%",
                "",
                "",
                ("443", "400-500")
            )
            .unwrap(),
            "--wf-tcp=443 --wf-udp=400-500"
        );
    }
    #[test]
    fn zapret2_profiles_and_paths() {
        let bat = r#"start "zapret" "%BIN%WINWS2.EXE" %YoutubeWSOptions% ^
--lua-init=@"%LUA%blobs.lua" %YoutubeWSProfile% --name="Domain Quic" --filter-tcp=%GameFilterTCP%"#;
        for mode in ["disabled", "ws-fake", "ws-disorder", "ws-disorder2"] {
            let (engine, args) =
                parse_strategy(bat, "", "", ("443", "12"), "C:\\Мой путь\\lua\\", mode).unwrap();
            assert_eq!(engine, Engine::Winws2);
            assert!(!args.contains('%'));
            assert!(args.contains(r#"--lua-init=@"C:\Мой путь\lua\blobs.lua""#));
            assert!(args.ends_with("--filter-tcp=443"));
            assert_eq!(args.contains("--name=GooglevideoWS"), mode != "disabled");
            assert_eq!(args.contains("--blob=gz:"), mode == "ws-fake");
        }
    }

    #[test]
    fn natural_strategy_order() {
        let mut names = [
            "general (ALT10)",
            "general (ALT2)",
            "general",
            "general (ALT)",
        ];
        names.sort_by_key(|name| strategy_sort_key(name));
        assert_eq!(
            names,
            [
                "general",
                "general (ALT)",
                "general (ALT2)",
                "general (ALT10)"
            ]
        );
    }

    /// Папка Zapret из `ZUI_ZAPRET_DIR`, если задана, иначе из проекта. Так можно
    /// проверить свежий набор Flowseal: `ZUI_ZAPRET_DIR=… cargo test bundled`.
    #[test]
    fn bundled_strategies_reference_existing_files() {
        let root = std::env::var_os("ZUI_ZAPRET_DIR")
            .map(std::path::PathBuf::from)
            .into_iter()
            .chain(
                ["runtime/zapret", "../../runtime/zapret"]
                    .into_iter()
                    .map(std::path::PathBuf::from),
            )
            .find(|p| crate::zapret::install::is_installed(p));
        let Some(root) = root else {
            return;
        };
        let root = std::path::absolute(root).unwrap();
        if std::env::var_os("ZUI_ZAPRET_DIR").is_some() {
            crate::zapret::ensure_user_lists(&root.join("lists")).unwrap();
        }
        let strategies = crate::zapret::load_strategies(&root).unwrap();
        let count = strategies.len();
        let expected = std::fs::read_dir(&root)
            .unwrap()
            .flatten()
            .filter(|e| {
                e.file_name()
                    .to_string_lossy()
                    .to_ascii_lowercase()
                    .starts_with("general")
                    && e.path().extension().is_some_and(|ext| ext == "bat")
            })
            .count();
        assert_eq!(count, expected);
        for strategy in strategies {
            let args = &strategy.raw_args;
            assert!(
                root.join("bin")
                    .join(strategy.engine.executable())
                    .is_file()
            );
            assert!(args.contains("--wf-tcp"));
            assert!(args.split('"').step_by(2).all(|part| !part.contains('^')));
            crate::zapret::strategies::validate_args(args).unwrap();
        }
        assert!(count > 0);
        println!("Checked {count} bundled strategies");
    }
}
