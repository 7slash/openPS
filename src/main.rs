#[cfg(target_os = "macos")]
mod input;
#[cfg(target_os = "macos")]
mod mac;
mod offline;
mod wave;

fn standalone_settings() -> openps::Settings {
    openps::Settings {
        position: openps::Position::Strings,
        ..Default::default()
    }
}

// A single number has always selected room level. Keep that convention
// and make lid position the optional second percentage on both scores.
fn render_levels(
    mut args: impl Iterator<Item = std::ffi::OsString>,
    default_room: u8,
) -> Option<(u8, u8)> {
    let mut percent = |default| match args.next() {
        None => Some(default),
        Some(value) => value.to_str()?.parse::<u8>().ok().filter(|&x| x <= 100),
    };
    let room = percent(default_room)?;
    let lid = percent(100)?;
    args.next().is_none().then_some((room, lid))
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
            (
                "Usage: openps --concert FILE.wav [ROOM_PERCENT [LID_PERCENT]] (0–100)",
                68,
            )
        } else {
            (
                "Usage: openps --study FILE.wav [ROOM_PERCENT [LID_PERCENT]] (0–100)",
                0,
            )
        };
        let path = args.next().ok_or(usage)?;
        let (room, lid) = render_levels(args, default_room).ok_or(usage)?;
        let render = if concert {
            offline::concert
        } else {
            offline::study
        };
        return render(std::path::Path::new(&path), room, lid).map_err(|e| e.to_string());
    }
    let preview = flag.as_deref() == Some("--preview".as_ref());
    if flag.is_some() && !preview {
        println!(
            "openps                               Play the piano (macOS)\n\
             openps --render FILE                 Write a stereo demo WAV\n\
             openps --study FILE [ROOM [LID]]     Write the listening study WAV\n\
             openps --concert FILE [ROOM [LID]]   Write December Light to WAV\n\
             openps --preview                     Save an offscreen PNG (macOS)\n\n\
             ROOM and LID are percentages from 0 to 100. LID defaults to 100 (fully open)."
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

#[cfg(test)]
mod tests {
    use super::render_levels;

    #[test]
    fn room_and_lid_percentages_preserve_the_original_render_defaults() {
        let levels =
            |s: &str, default| render_levels(s.split_whitespace().map(Into::into), default);
        assert_eq!(levels("", 68), Some((68, 100)));
        assert_eq!(levels("", 0), Some((0, 100)));
        assert_eq!(levels("38", 0), Some((38, 100)));
        assert_eq!(levels("68 0", 68), Some((68, 0)));
        assert_eq!(levels("0 50", 0), Some((0, 50)));
        assert_eq!(levels("100 100", 68), Some((100, 100)));
        for bad in ["101", "0 101", "0 -1", "0 0 0", "50 open"] {
            assert!(levels(bad, 68).is_none(), "{bad}");
        }
    }
}
