//! Türkçe ve İngilizce. Her metin iki dilde yan yana yazılır, böylece biri
//! unutulamaz; dil değişince bütün ekranlar bir sonraki çizimde yeni dili gösterir.

use std::sync::atomic::{AtomicBool, Ordering};
use windows_sys::Win32::Globalization::{GetLocaleInfoEx, GetUserDefaultUILanguage};

static INGILIZCE: AtomicBool = AtomicBool::new(false);

pub fn ingilizce() -> bool {
    INGILIZCE.load(Ordering::Relaxed)
}

pub fn sec(ingilizce: bool) {
    INGILIZCE.store(ingilizce, Ordering::Relaxed);
}

/// Kullanıcı seçim yapmadıysa: Windows Türkçeyse Türkçe, değilse İngilizce.
pub fn windows_ingilizce() -> bool {
    const TURKCE: u16 = 0x1F;
    unsafe { GetUserDefaultUILanguage() & 0x3FF != TURKCE }
}

/// Geçerli dildeki metni verir.
pub fn iki(tr: &'static str, en: &'static str) -> &'static str {
    if ingilizce() { en } else { tr }
}

/// `format!` gibi, ama iki dilli: `ikif!("{n} kayıt", "{n} records")`.
#[macro_export]
macro_rules! ikif {
    ($tr:literal, $en:literal $(, $a:expr)* $(,)?) => {
        if $crate::dil::ingilizce() { format!($en $(, $a)*) } else { format!($tr $(, $a)*) }
    };
}

/// Windows'un bölge ayarındaki liste ayracı ve ondalık işareti. Excel dosyayı buna göre açar.
pub fn tablo_isaretleri() -> (String, String) {
    let al = |tur: u32, yoksa: &str| {
        let mut b = [0u16; 8];
        let n = unsafe { GetLocaleInfoEx(std::ptr::null(), tur, b.as_mut_ptr(), b.len() as i32) };
        if n > 1 { String::from_utf16_lossy(&b[..n as usize - 1]) } else { yoksa.into() }
    };
    (al(0x0C, ";"), al(0x0E, ","))
}
