//! December Light. An original miniature in 6/8, from F-sharp minor to A.
//! Times and finger lengths are in milliseconds. Every sound, including
//! the final pedal lift, comes through the normal performance controls.
use super::Event;

pub(super) const SECONDS: usize = 37;

#[derive(Default)]
struct Score(Vec<(usize, Event)>);

impl Score {
    fn note(&mut self, at: usize, key: u8, velocity: u8, length: usize) {
        let lift = match length {
            ..=165 => 92,
            166..=300 => 73,
            301..=620 => 57,
            _ => 42,
        };
        self.0.push((at, Event::Key(key, velocity)));
        self.0.push((at + length, Event::Release(key, lift)));
    }

    fn phrase(&mut self, at: usize, notes: &[(usize, u8, u8, usize)]) {
        for &(offset, key, velocity, length) in notes {
            self.note(at + offset, key, velocity, length);
        }
    }

    fn pedal(&mut self, at: usize, value: u8) {
        self.0.push((at, Event::Pedal(64, value)));
    }
}

pub(super) fn score() -> Vec<(usize, Event)> {
    let mut s = Score::default();
    // Bar lines, broken chords, bass accent and pedal depth. The left
    // hand moves ahead into each second beat and waits on the last eighth.
    let accompaniment = [
        (1160, [42, 49, 57, 61, 64, 61], 53, 85),
        (3190, [38, 45, 54, 61, 66, 61], 57, 99),
        (5170, [37, 45, 52, 57, 64, 57], 56, 88),
        (7120, [40, 47, 56, 59, 54, 47], 51, 78),
        (9340, [35, 42, 50, 57, 61, 66], 62, 100),
        (11190, [33, 45, 50, 54, 61, 66], 63, 93),
        (13020, [40, 47, 56, 59, 64, 68], 68, 106),
        (14800, [32, 44, 53, 59, 61, 65], 65, 85),
        (16940, [30, 42, 49, 57, 61, 66], 81, 120),
        (18630, [38, 45, 54, 57, 61, 66], 79, 111),
        (20290, [40, 47, 52, 57, 61, 64], 84, 118),
        (21990, [40, 47, 52, 56, 62, 59], 73, 91),
        (24250, [38, 45, 54, 57, 64, 61], 56, 83),
        (26340, [35, 42, 50, 57, 61, 54], 52, 78),
        (28480, [40, 47, 54, 59, 56, 47], 48, 72),
    ];
    for (i, &(start, keys, accent, depth)) in accompaniment.iter().enumerate() {
        let next = accompaniment.get(i + 1).map_or(30860, |bar| bar.0);
        let span = next - start;
        let times = match i {
            3 | 7 | 11 | 14 => [0, 152, 310, 468, 651, 829],
            8..=10 => [0, 176, 337, 493, 649, 809],
            _ => [0, 169, 326, 491, 653, 815],
        };
        let touch = [4, 12, 16, 9, 14, 19];
        for (j, key) in keys.into_iter().enumerate() {
            let length = span * [22, 18, 16, 20, 16, 12][j] / 100;
            s.note(
                start + span * times[j] / 1000,
                key,
                accent - touch[j],
                length,
            );
        }
        // Change harmony under the fingers, clearing the previous bass
        // just after the new one has sounded.
        s.pedal(start + 58, depth);
        s.pedal(next - 104, 61);
        s.pedal(next + 6, 0);
    }

    // A pickup alone, then the same falling line over changing bass.
    s.phrase(
        0,
        &[(170, 76, 67, 478), (602, 73, 56, 300), (888, 71, 49, 240)],
    );
    s.phrase(
        1160,
        &[
            (24, 69, 65, 998),
            (988, 68, 55, 256),
            (1298, 69, 61, 330),
            (1647, 73, 72, 410),
        ],
    );
    s.phrase(
        3190,
        &[
            (0, 69, 46, 997),
            (41, 76, 77, 661),
            (699, 78, 68, 260),
            (980, 76, 62, 651),
            (1636, 73, 53, 362),
        ],
    );
    s.phrase(
        5170,
        &[
            (17, 71, 65, 310),
            (330, 73, 69, 882),
            (1014, 69, 54, 521),
            (1600, 66, 55, 294),
        ],
    );
    s.phrase(
        7120,
        &[
            (22, 68, 63, 719),
            (750, 66, 48, 329),
            (1103, 64, 45, 740),
            (1796, 69, 57, 183),
            (2001, 73, 62, 189),
        ],
    );

    // The answer climbs into the undamped register.
    s.phrase(
        9340,
        &[
            (22, 74, 77, 518),
            (610, 78, 80, 274),
            (886, 81, 85, 657),
            (1486, 78, 67, 292),
        ],
    );
    s.phrase(
        11190,
        &[
            (13, 76, 78, 482),
            (472, 73, 66, 386),
            (904, 69, 72, 278),
            (1190, 73, 74, 260),
            (1483, 78, 80, 297),
        ],
    );
    s.phrase(
        13020,
        &[
            (10, 80, 88, 508),
            (553, 83, 81, 260),
            (834, 88, 94, 389),
            (1210, 85, 72, 140),
            (1370, 83, 75, 145),
            (1530, 80, 69, 200),
        ],
    );
    s.phrase(
        14800,
        &[
            (32, 78, 79, 480),
            (523, 77, 74, 536),
            (1078, 73, 75, 547),
            (1600, 68, 61, 207),
            (1875, 73, 77, 202),
        ],
    );

    // A wider voicing and a second, faster pulse across the crest.
    s.phrase(
        16940,
        &[
            (26, 66, 69, 640),
            (45, 69, 74, 623),
            (69, 78, 98, 590),
            (678, 76, 75, 140),
            (825, 73, 84, 273),
            (1108, 76, 82, 147),
            (1258, 78, 88, 140),
            (1406, 81, 96, 236),
        ],
    );
    s.phrase(
        18630,
        &[
            (11, 69, 76, 752),
            (22, 78, 81, 764),
            (41, 85, 103, 416),
            (491, 83, 77, 151),
            (654, 81, 86, 151),
            (825, 78, 89, 275),
            (1114, 76, 73, 136),
            (1264, 78, 82, 131),
            (1417, 81, 93, 222),
        ],
    );
    s.phrase(
        20290,
        &[
            (22, 73, 77, 660),
            (37, 81, 94, 621),
            (58, 88, 110, 487),
            (572, 85, 87, 221),
            (827, 83, 96, 327),
            (1153, 81, 85, 226),
            (1387, 76, 78, 265),
        ],
    );
    s.phrase(
        21990,
        &[
            (35, 68, 63, 746),
            (59, 74, 74, 725),
            (83, 83, 93, 440),
            (541, 80, 83, 165),
            (729, 78, 78, 170),
            (924, 76, 72, 480),
            (1418, 74, 60, 310),
            (1750, 71, 55, 272),
        ],
    );

    // Una corda on the return. Leave the last chord to the open strings.
    s.0.push((24124, Event::Pedal(67, 127)));
    s.phrase(
        24250,
        &[(49, 76, 72, 970), (991, 73, 60, 589), (1603, 71, 53, 442)],
    );
    s.phrase(
        26340,
        &[
            (15, 69, 61, 692),
            (715, 66, 58, 368),
            (1098, 62, 52, 524),
            (1679, 66, 55, 411),
        ],
    );
    s.phrase(
        28480,
        &[
            (36, 69, 63, 921),
            (971, 68, 57, 558),
            (1537, 66, 46, 399),
            (1970, 64, 40, 336),
        ],
    );
    s.0.push((30782, Event::Pedal(67, 0)));
    s.phrase(
        30860,
        &[
            (0, 33, 40, 1422),
            (69, 45, 37, 1280),
            (123, 52, 36, 1233),
            (210, 59, 39, 1194),
            (272, 61, 43, 1113),
            (348, 64, 38, 1044),
            (436, 69, 53, 1358),
            (1538, 76, 39, 618),
        ],
    );
    s.pedal(31076, 103);
    s.pedal(34900, 69);
    s.pedal(35140, 52);
    s.pedal(35340, 0);
    s.0.sort_by_key(|event| event.0);
    s.0
}
