// A double-clicked piano shouldn't open a console window. The offline
// commands borrow the console they were started from instead.
#![cfg_attr(windows, windows_subsystem = "windows")]

#[cfg(target_arch = "x86_64")]
mod fpu;
#[cfg(any(target_os = "macos", windows))]
mod host;
#[cfg(any(target_os = "macos", windows))]
mod input;
#[cfg(any(target_os = "macos", windows, test))]
mod live;
mod offline;
mod wave;

// A single number has always selected room level. Keep that convention
// and make lid position the optional second percentage on each score.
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

fn main() -> std::process::ExitCode {
    #[cfg(windows)]
    host::attach_console();
    #[cfg(target_arch = "x86_64")]
    fpu::flush_subnormals();
    match run() {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("Error: {e}");
            // Only the desktop app has no console to print to.
            #[cfg(windows)]
            if std::env::args_os().len() == 1 {
                host::alert(&e);
            }
            std::process::ExitCode::FAILURE
        }
    }
}

fn run() -> Result<(), String> {
    let mut args = std::env::args_os().skip(1);
    let mut flag = args.next();
    let mut make = openps::Make::default();
    if flag.as_deref() == Some("--piano".as_ref()) {
        make = (args.next())
            .and_then(|name| openps::Make::named(name.to_str()?))
            .ok_or("Pianos: steinway, yamaha, fazioli, boesendorfer")?;
        flag = args.next();
    }
    if flag.as_deref() == Some("--render".as_ref()) {
        let path = args.next().ok_or("Usage: openps --render FILE.wav")?;
        return offline::demo(std::path::Path::new(&path), make).map_err(|e| e.to_string());
    }
    type Render = fn(&std::path::Path, openps::Make, u8, u8) -> std::io::Result<()>;
    let name = flag.as_deref().and_then(|s| s.to_str()).unwrap_or_default();
    let score: Option<(Render, u8)> = match name {
        "--concert" => Some((offline::concert, 68)),
        "--study" => Some((offline::study, 0)),
        "--singles" => Some((offline::singles, 0)),
        _ => None,
    };
    if let Some((render, default_room)) = score {
        let usage =
            || format!("Usage: openps {name} FILE.wav [ROOM_PERCENT [LID_PERCENT]] (0–100)");
        let path = args.next().ok_or_else(usage)?;
        let (room, lid) = render_levels(args, default_room).ok_or_else(usage)?;
        return render(std::path::Path::new(&path), make, room, lid).map_err(|e| e.to_string());
    }
    let preview = flag.as_deref() == Some("--preview".as_ref());
    if flag.is_some() && !preview {
        println!(
            "openps                               Play the piano (macOS, Windows)\n\
             openps --render FILE                 Write a stereo demo WAV\n\
             openps --singles FILE [ROOM [LID]]   Write isolated keys at the bench\n\
             openps --study FILE [ROOM [LID]]     Write the listening study WAV\n\
             openps --concert FILE [ROOM [LID]]   Write December Light to WAV\n\
             openps --preview                     Save an offscreen PNG (macOS, Windows)\n\n\
             --piano NAME before any of them picks steinway, yamaha, fazioli or\n\
             boesendorfer. The app remembers the piano that was last chosen.\n\
             ROOM and LID are percentages from 0 to 100. LID defaults to 100 (fully open)."
        );
        return Ok(());
    }
    #[cfg(any(target_os = "macos", windows))]
    return host::run(preview);
    #[cfg(not(any(target_os = "macos", windows)))]
    Err(
        "The desktop host requires macOS or Windows. Try --render demo.wav for the portable physical model."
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
