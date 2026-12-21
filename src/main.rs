#[cfg(target_os = "macos")]
mod input;
#[cfg(target_os = "macos")]
mod mac;
mod offline;

fn standalone_settings() -> openps::Settings {
    openps::Settings {
        position: openps::Position::Strings,
        ..Default::default()
    }
}

fn main() -> Result<(), String> {
    let mut args = std::env::args_os().skip(1);
    let flag = args.next();
    if flag.as_deref() == Some("--render".as_ref()) {
        let path = args.next().ok_or("Usage: openps --render FILE.wav")?;
        return offline::demo(std::path::Path::new(&path)).map_err(|e| e.to_string());
    }
    let concert = flag.as_deref() == Some("--concert".as_ref());
    if concert || flag.as_deref() == Some("--study".as_ref()) {
        let (usage, default_room) = if concert {
            ("Usage: openps --concert FILE.wav [ROOM_PERCENT 0–100]", 68)
        } else {
            ("Usage: openps --study FILE.wav [ROOM_PERCENT 0–100]", 0)
        };
        let path = args.next().ok_or(usage)?;
        let room = match args.next() {
            None => default_room,
            Some(value) => value
                .to_str()
                .and_then(|s| s.parse::<u8>().ok())
                .filter(|&x| x <= 100)
                .ok_or(usage)?,
        };
        if args.next().is_some() {
            return Err(usage.into());
        }
        let render = if concert {
            offline::concert
        } else {
            offline::study
        };
        return render(std::path::Path::new(&path), room).map_err(|e| e.to_string());
    }
    let preview = flag.as_deref() == Some("--preview".as_ref());
    if flag.is_some() && !preview {
        println!(
            "openps                               Play the piano (macOS)\n\
             openps --render FILE                 Write a stereo demo WAV\n\
             openps --study FILE [ROOM_PERCENT]   Write the listening study WAV\n\
             openps --concert FILE [ROOM_PERCENT]  Write December Light to WAV\n\
             openps --preview                      Save an offscreen PNG (macOS)"
        );
        return Ok(());
    }
    #[cfg(target_os = "macos")]
    return mac::run(preview);
    #[cfg(not(target_os = "macos"))]
    Err(
        "The desktop host requires macOS. Try --render demo.wav for the portable physical model."
            .into(),
    )
}
