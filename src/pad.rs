use crate::shared::State;

fn axis(v: u8) -> i16 {
    if v >= 128 {
        ((v as i32 - 128) * 32767 / 127) as i16
    } else {
        (v as i32 - 128).saturating_mul(256) as i16
    }
}
pub fn decode(bytes: &[u8], bt: bool) -> Option<(State, bool)> {
    let (b, t) = match (bt, bytes.first()?, bytes.len()) {
        (false, 1, 64..) => (&bytes[1..], 7),
        (true, 0x31, 78..) => (&bytes[2..], 7),
        (true, 1, 10..) => (&bytes[1..], 4),
        _ => return None,
    };
    let (lt, rt) = if t == 4 { (b[7], b[8]) } else { (b[4], b[5]) };
    let dpad = [1, 9, 8, 10, 2, 6, 4, 5, 0, 0, 0, 0, 0, 0, 0, 0][(b[t] & 15) as usize];
    let mut buttons = dpad;
    // Square, Cross, Circle, Triangle, shoulders, Create/Options, L3/R3.
    for (i, mask) in [
        0x4000, 0x1000, 0x2000, 0x8000, 0x100, 0x200, 0, 0, 0x20, 0x10, 0x40, 0x80,
    ]
    .iter()
    .enumerate()
    {
        if (u16::from_le_bytes([b[t], b[t + 1]]) & (16u16 << i)) != 0 {
            buttons |= *mask;
        }
    }
    Some((
        State {
            buttons,
            lt,
            rt,
            lx: axis(b[0]),
            ly: axis(b[1]).saturating_neg(),
            rx: axis(b[2]),
            ry: axis(b[3]).saturating_neg(),
            packet: 0,
        },
        b[t + 2] & 2 != 0,
    ))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    Pepper,
    Tea,
    Free,
}
impl Mode {
    pub fn next(self) -> Self {
        match self {
            Self::Pepper => Self::Tea,
            Self::Tea => Self::Free,
            Self::Free => Self::Pepper,
        }
    }
    pub fn label(self) -> &'static str {
        match self {
            Self::Pepper => "Pepper Grinder / Перечница · пульсация",
            Self::Tea => "Teapot / Чайник · упор со срывом",
            Self::Free => "Free / Свободные курки",
        }
    }
}
fn effect(mode: u8, start: u8, power: u32, hz: u8) -> [u8; 11] {
    let mut out = [0u8; 11];
    out[0] = mode;
    let mut zones = 0u16;
    let mut forces = 0u32;
    for i in start..10 {
        zones |= 1 << i;
        forces |= (power - 1) << (3 * i);
    }
    out[1..3].copy_from_slice(&zones.to_le_bytes());
    out[3..7].copy_from_slice(&forces.to_le_bytes());
    out[9] = hz;
    out
}
pub fn crc(bytes: &[u8]) -> u32 {
    let mut c = !0u32;
    for b in std::iter::once(&0xa2).chain(bytes) {
        c ^= *b as u32;
        for _ in 0..8 {
            c = (c >> 1) ^ (0xedb88320 & 0u32.wrapping_sub(c & 1));
        }
    }
    !c
}
pub fn output(bt: bool, seq: u8, mode: Mode, motors: Option<u32>) -> Vec<u8> {
    let mut data = vec![0u8; if bt { 78 } else { 63 }];
    let start = if bt {
        data[..3].copy_from_slice(&[0x31, seq << 4, 0x10]);
        3
    } else {
        data[0] = 2;
        1
    };
    let common = &mut data[start..];
    common[0] = 12; // change only the two adaptive triggers unless rumble was requested
    if let Some(v) = motors {
        common[0] |= 3;
        common[2] = (v >> 24) as u8;
        common[3] = (v >> 8) as u8;
    }
    let off = [5, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
    let right = match mode {
        Mode::Pepper => effect(0x26, 2, 4, 17),
        Mode::Tea => [0x25, 0x84, 0, 4, 0, 0, 0, 0, 0, 0, 0],
        Mode::Free => off,
    };
    let left = if mode == Mode::Free {
        off
    } else {
        effect(0x21, 2, 2, 0)
    };
    common[10..21].copy_from_slice(&right);
    common[21..32].copy_from_slice(&left);
    if bt {
        let hash = crc(&data[..74]);
        data[74..].copy_from_slice(&hash.to_le_bytes());
    }
    data
}
#[test]
fn analog_and_buttons() {
    let mut b = [0u8; 64];
    b[..11].copy_from_slice(&[1, 128, 0, 255, 128, 32, 231, 0, 0x21, 0x12, 2]);
    let (s, p) = decode(&b, false).unwrap();
    assert_eq!(
        (s.buttons, s.lt, s.rt, s.lx, s.ly, s.rx, s.ry, p),
        (0x1229, 32, 231, 0, 32767, 32767, 0, true)
    );
    let mut radio = [0u8; 78];
    radio[0] = 0x31;
    radio[2..65].copy_from_slice(&b[1..]);
    assert_eq!(decode(&radio, true), Some((s, p)));
    assert!(decode(&b[..8], false).is_none());
}
#[test]
fn button_layout() {
    for (i, expected) in [
        0x4000, 0x1000, 0x2000, 0x8000, 0x100, 0x200, 0, 0, 0x20, 0x10, 0x40, 0x80,
    ]
    .iter()
    .enumerate()
    {
        let mut b = [1, 128, 128, 128, 128, 8, 0, 0, 255, 128];
        b[5 + i / 8 + ((i % 8 + 4) / 8)] |= 1 << ((i + 4) % 8);
        let (s, _) = decode(&b, true).unwrap();
        assert_eq!((s.buttons, s.lt, s.rt), (*expected, 255, 128));
    }
}
#[test]
fn reports() {
    let u = output(false, 1, Mode::Pepper, None);
    assert_eq!(
        (u.len(), u[0], u[1], u[11], u[12], u[13], u[20], u[22]),
        (63, 2, 12, 0x26, 252, 3, 17, 0x21)
    );
    let b = output(true, 7, Mode::Tea, Some(0x12233445));
    assert_eq!(&b[..7], &[0x31, 0x70, 0x10, 15, 0, 0x12, 0x34]);
    assert_eq!(&b[13..17], &[0x25, 0x84, 0, 4]);
    assert_eq!(b.len(), 78);
    assert_eq!(&b[74..], &crc(&b[..74]).to_le_bytes());
    let off = output(false, 0, Mode::Free, Some(0));
    assert_eq!((off[11], off[22], off[3], off[4]), (5, 5, 0, 0));
}
