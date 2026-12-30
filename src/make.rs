//! The four concert grands. The CFX is the reference model. The others are
//! described by their own stringing and by ratios to it, which come from
//! published dimensions and from measurements of recorded single notes. See
//! "Four pianos" in docs/model.md.

use crate::HIGH;

/// One of the instruments that `Piano::of` builds.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Make {
    /// Steinway & Sons D-274.
    Steinway,
    /// Yamaha CFX.
    #[default]
    Yamaha,
    /// Fazioli F278.
    Fazioli,
    /// Bösendorfer 290 Imperial, with nine more keys in the bass.
    Boesendorfer,
}

impl Make {
    pub const ALL: [Self; 4] = [
        Self::Steinway,
        Self::Yamaha,
        Self::Fazioli,
        Self::Boesendorfer,
    ];

    /// Maker and model, as shown to the player.
    pub fn title(self) -> [&'static str; 2] {
        match self {
            Self::Steinway => ["Steinway", "D-274"],
            Self::Yamaha => ["Yamaha", "CFX"],
            Self::Fazioli => ["Fazioli", "F278"],
            Self::Boesendorfer => ["Bösendorfer", "290 Imperial"],
        }
    }

    /// A plain word for files and the command line.
    pub fn name(self) -> &'static str {
        match self {
            Self::Steinway => "steinway",
            Self::Yamaha => "yamaha",
            Self::Fazioli => "fazioli",
            Self::Boesendorfer => "boesendorfer",
        }
    }

    pub fn named(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|make| make.name() == name)
    }

    /// The lowest key.
    pub fn low(self) -> u8 {
        match self {
            Self::Boesendorfer => 12,
            _ => 21,
        }
    }

    pub fn keys(self) -> usize {
        usize::from(HIGH - self.low()) + 1
    }

    pub(crate) fn traits(self) -> &'static Traits {
        match self {
            Self::Steinway => &STEINWAY,
            Self::Yamaha => &YAMAHA,
            Self::Fazioli => &FAZIOLI,
            Self::Boesendorfer => &BOESENDORFER,
        }
    }
}

/// Values by MIDI note, interpolated in proportion.
pub(crate) type Knots = &'static [(u8, f32)];

/// What sets one piano apart. A plain ratio of 1 stands for the CFX.
pub(crate) struct Traits {
    /// Highest note with one wire, and with two.
    pub singles: u8,
    pub pairs: u8,
    /// Ratios of the string dimensions.
    pub length: Knots,
    pub core: Knots,
    pub tension: Knots,
    /// Ratio of the hammer stiffness, and of the distance from the front end
    /// to the strike line.
    pub hammer: Knots,
    pub strike: Knots,
    /// Ratios of the losses of a whole wire and of its upper partials.
    pub loss: Knots,
    pub upper_loss: Knots,
    /// Ratio of the detuning within a unison.
    pub unison: Knots,
    /// Ratio of the grip of the strings on the soundboard.
    pub bridge: Knots,
    /// Level of the note, through the speed of the hammer.
    pub level: Knots,
    /// Ratio of the knock of the action.
    pub knock: f32,
    /// Ratio of the string segments beyond the bearings.
    pub duplex: f32,
    /// How far the outer octaves are stretched, in cents at A0 and C8.
    pub stretch: [f32; 2],
    /// Length and width of the vibrating panel in metres, the ratio of its
    /// resonance frequencies and the ratio of its losses.
    pub panel: [f32; 2],
    pub pitch: f32,
    pub damping: f32,
    /// Level in dB below 150 Hz, above 1 kHz, above 5 kHz, and the width.
    pub voice: [f32; 4],
    /// A broad colour of the case: hertz, dB, and the bandwidth in octaves.
    pub body: [f32; 3],
}

const ONE: Knots = &[(21, 1.)];

const YAMAHA: Traits = Traits {
    singles: 28,
    pairs: 33,
    length: ONE,
    core: ONE,
    tension: ONE,
    hammer: ONE,
    strike: ONE,
    loss: ONE,
    upper_loss: ONE,
    unison: ONE,
    bridge: ONE,
    level: ONE,
    knock: 1.,
    duplex: 1.,
    stretch: [0., 0.],
    panel: [1.90, 1.31],
    pitch: 1.,
    damping: 1.,
    voice: [1.5, 9.5, 5.5, 5.],
    body: [400., 0., 1.],
};

// Ratios of a recorded D-274 to a recorded Yamaha concert grand, smoothed:
// stiffer bass wires, lighter wires above, and partials that fade sooner.
const STEINWAY: Traits = Traits {
    length: &[(21, 0.95), (40, 0.97), (60, 1.)],
    core: &[
        (24, 1.15),
        (36, 1.15),
        (42, 1.12),
        (48, 1.),
        (56, 0.92),
        (68, 0.93),
        (81, 0.89),
        (90, 0.86),
    ],
    hammer: &[
        (21, 1.35),
        (30, 1.12),
        (40, 1.06),
        (48, 1.05),
        (56, 0.80),
        (74, 0.76),
        (84, 1.),
        (96, 1.20),
        (108, 1.15),
    ],
    strike: &[(24, 0.92), (40, 0.94), (54, 0.97), (74, 1.), (90, 0.98)],
    loss: &[(21, 1.15), (40, 1.18), (60, 1.22), (84, 1.20), (108, 1.12)],
    upper_loss: &[(24, 1.), (38, 1.10), (56, 1.22), (70, 1.36), (108, 1.36)],
    unison: &[(21, 1.10), (108, 1.10)],
    bridge: &[(24, 1.04), (40, 1.10), (60, 1.14), (84, 1.12), (104, 1.)],
    knock: 1.1,
    duplex: 1.25,
    stretch: [-1., 5.],
    panel: [1.89, 1.30],
    voice: [1.2, 10., 5.5, 5.],
    body: [520., 0.8, 1.4],
    ..YAMAHA
};

// In the same way from a nine-foot Fazioli: supple wires at both ends, a
// strong second partial in the bass and a pure, slowly fading middle.
const FAZIOLI: Traits = Traits {
    length: &[(21, 1.03), (40, 1.02), (60, 1.), (80, 1.03), (108, 1.04)],
    core: &[
        (24, 0.96),
        (34, 0.98),
        (42, 0.92),
        (50, 0.98),
        (66, 1.02),
        (74, 0.97),
        (82, 0.91),
        (92, 0.97),
    ],
    hammer: &[
        (21, 1.12),
        (30, 1.),
        (40, 0.80),
        (58, 0.80),
        (74, 0.86),
        (82, 1.18),
        (108, 1.12),
    ],
    strike: &[(24, 1.03), (48, 1.), (80, 0.97)],
    loss: &[(21, 0.88), (45, 0.84), (64, 0.90), (84, 1.06), (108, 1.10)],
    upper_loss: &[(24, 0.90), (48, 0.92), (72, 0.96), (90, 1.)],
    unison: &[(21, 0.85), (108, 0.85)],
    knock: 0.85,
    duplex: 1.45,
    stretch: [0., 1.5],
    panel: [1.93, 1.31],
    damping: 0.92,
    voice: [2.4, 9.5, 6.3, 5.6],
    ..YAMAHA
};

// No free recording of an Imperial was at hand. This follows its dimensions
// and stringing, and the usual description: warm, with a strong fundamental
// and a long tone. The case takes part, and there is hardly any duplex.
const BOESENDORFER: Traits = Traits {
    singles: 27,
    pairs: 37,
    length: &[(12, 1.06), (28, 1.05), (45, 1.02), (60, 1.)],
    core: &[(12, 0.95), (40, 0.95), (60, 0.98), (88, 1.)],
    hammer: &[
        (12, 0.95),
        (28, 0.84),
        (45, 0.72),
        (70, 0.70),
        (88, 0.80),
        (108, 0.90),
    ],
    strike: &[(12, 1.04), (48, 1.03), (80, 1.)],
    loss: &[(12, 0.80), (40, 0.80), (64, 0.86), (88, 0.95), (108, 1.)],
    upper_loss: &[(12, 1.10), (40, 1.25), (64, 1.35), (88, 1.25)],
    unison: &[(12, 0.90), (108, 0.90)],
    bridge: &[(12, 1.04), (40, 0.96), (64, 0.90), (108, 0.94)],
    level: &[(12, 1.), (40, 1.), (56, 1.06), (80, 1.08), (108, 1.08)],
    knock: 0.8,
    duplex: 0.35,
    stretch: [1.5, 0.],
    panel: [2.02, 1.40],
    pitch: 0.9,
    damping: 0.94,
    voice: [3.6, 7.6, 3.2, 5.4],
    body: [260., 1.4, 1.3],
    ..YAMAHA
};
