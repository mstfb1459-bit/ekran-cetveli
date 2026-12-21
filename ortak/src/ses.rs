//! Yumuşak çan sesi: dosyasız, program içinde üretilir.

use std::sync::Mutex;
use windows_sys::Win32::Media::Audio::{PlaySoundW, SND_ASYNC, SND_MEMORY, SND_NODEFAULT};

const HIZ: u32 = 44_100;

/// Çalınan ses bitene dek bellekte kalmalı.
static CALAN: Mutex<Vec<u8>> = Mutex::new(Vec::new());

/// Notaları (frekans, başlangıç saniyesi) çan tınısıyla WAV'a çevirir.
pub fn wav(notalar: &[(f32, f32)], duzey: f32) -> Vec<u8> {
    let son = notalar.iter().map(|n| n.1).fold(0.0, f32::max) + 1.6;
    let adet = (son * HIZ as f32) as usize;
    let mut v = Vec::with_capacity(44 + adet * 2);
    let uzun = (adet * 2) as u32;
    v.extend(b"RIFF");
    v.extend((36 + uzun).to_le_bytes());
    v.extend(b"WAVEfmt ");
    v.extend(16u32.to_le_bytes());
    v.extend([1, 0, 1, 0]);
    v.extend(HIZ.to_le_bytes());
    v.extend((HIZ * 2).to_le_bytes());
    v.extend([2, 0, 16, 0]);
    v.extend(b"data");
    v.extend(uzun.to_le_bytes());
    for i in 0..adet {
        let t = i as f32 / HIZ as f32;
        let mut s = 0.0;
        for &(f, bas) in notalar {
            let d = t - bas;
            if d < 0.0 {
                continue;
            }
            let giris = (d / 0.006).min(1.0);
            let w = std::f32::consts::TAU * f * d;
            s += giris
                * ((-3.2 * d).exp() * w.sin()
                    + 0.35 * (-5.5 * d).exp() * (2.0 * w).sin()
                    + 0.18 * (-8.0 * d).exp() * (3.01 * w).sin());
        }
        // Sonda tıkırtı kalmasın.
        let s = s * 0.42 * ((son - t) / 0.08).min(1.0);
        v.extend((((s * duzey.clamp(0.0, 1.0)).clamp(-1.0, 1.0) * 32_000.0) as i16).to_le_bytes());
    }
    v
}

/// Sesi arka planda çalar. Ses aygıtı yoksa `false` döner.
pub fn cal(notalar: &[(f32, f32)], duzey: f32) -> bool {
    let yeni = wav(notalar, duzey);
    let Ok(mut c) = CALAN.lock() else { return false };
    unsafe {
        // Önce eskisini durdur: arabelleği hâlâ okunuyor olabilir.
        PlaySoundW(std::ptr::null(), std::ptr::null_mut(), 0);
        *c = yeni;
        PlaySoundW(c.as_ptr().cast(), std::ptr::null_mut(), SND_MEMORY | SND_ASYNC | SND_NODEFAULT) != 0
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn wav_basligi_dogru() {
        let w = super::wav(&[(440.0, 0.0)], 1.0);
        assert_eq!(&w[..4], b"RIFF");
        assert_eq!(u32::from_le_bytes([w[40], w[41], w[42], w[43]]) as usize, w.len() - 44);
        assert!(w[44..].iter().any(|b| *b != 0));
        assert!(super::wav(&[(440.0, 0.0)], 0.0)[44..].iter().all(|b| *b == 0));
    }
}