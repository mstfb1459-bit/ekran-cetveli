//! Bağlı ekranlar: yeri, Windows ölçeği ve bir milimetrenin kaç piksel ettiği.

use crate::olcum::Alan;
use corseus_ortak::win::genis;
use std::ptr::{null, null_mut};
use windows_sys::core::BOOL;
use windows_sys::Win32::Foundation::{HWND, LPARAM, RECT};
use windows_sys::Win32::Graphics::Gdi::*;
use windows_sys::Win32::UI::HiDpi::{GetDpiForMonitor, MDT_EFFECTIVE_DPI};

#[derive(Clone, PartialEq, Debug)]
pub struct Monitor {
    pub ad: String,
    pub alan: Alan,
    /// Windows ölçeği: %150 için 1,5.
    pub olcek: f32,
    /// Ekranın kendi bildirdiği boya göre piksel / milimetre.
    pub px_mm: f32,
    /// Boy ekrandan mı geldi; değilse tahmindir.
    pub gercek: bool,
}

impl Monitor {
    /// "DISPLAY1" gibi kısa ad.
    pub fn kisa(&self) -> &str {
        self.ad.trim_start_matches(['\\', '.'])
    }
}

/// Ekranın bildirdiği boydan piksel / milimetre. Tutarsızsa `None`.
pub fn sikligi_hesapla(px: (i32, i32), mm: (i32, i32)) -> Option<f32> {
    let dene = |m: (i32, i32)| {
        if m.0 < 50 || m.1 < 50 {
            return None;
        }
        let (x, y) = (px.0 as f32 / m.0 as f32, px.1 as f32 / m.1 as f32);
        ((x / y - 1.0).abs() < 0.12 && (1.2..40.0).contains(&x)).then_some((x + y) * 0.5)
    };
    // Dik çevrilmiş ekran boyunu yatık hâliyle bildirebilir.
    dene(mm).or_else(|| dene((mm.1, mm.0)))
}

fn bilgi(m: HMONITOR) -> Option<Monitor> {
    unsafe {
        let mut b: MONITORINFOEXW = std::mem::zeroed();
        b.monitorInfo.cbSize = std::mem::size_of::<MONITORINFOEXW>() as u32;
        if GetMonitorInfoW(m, (&raw mut b).cast()) == 0 {
            return None;
        }
        let r = b.monitorInfo.rcMonitor;
        let son = b.szDevice.iter().position(|c| *c == 0).unwrap_or(b.szDevice.len());
        let ad = String::from_utf16_lossy(&b.szDevice[..son]);
        let (mut dx, mut dy) = (96, 96);
        GetDpiForMonitor(m, MDT_EFFECTIVE_DPI, &mut dx, &mut dy);
        let dc = CreateDCW(genis("DISPLAY").as_ptr(), genis(&ad).as_ptr(), null(), null());
        let mm = if dc.is_null() {
            (0, 0)
        } else {
            let v = (GetDeviceCaps(dc, HORZSIZE as i32), GetDeviceCaps(dc, VERTSIZE as i32));
            DeleteDC(dc);
            v
        };
        let alan = Alan::yeni(r.left, r.top, r.right, r.bottom);
        let s = sikligi_hesapla((alan.en(), alan.boy()), mm);
        Some(Monitor { ad, alan, olcek: dx as f32 / 96.0, px_mm: s.unwrap_or(dx as f32 / 25.4), gercek: s.is_some() })
    }
}

unsafe extern "system" fn topla(m: HMONITOR, _: HDC, _: *mut RECT, l: LPARAM) -> BOOL {
    let v = &mut *(l as *mut Vec<Monitor>);
    v.extend(bilgi(m));
    1
}

pub fn hepsi() -> Vec<Monitor> {
    let mut v: Vec<Monitor> = Vec::new();
    unsafe {
        EnumDisplayMonitors(null_mut(), null(), Some(topla), (&raw mut v) as LPARAM);
    }
    v
}

/// Pencerenin üstünde durduğu ekran.
pub fn pencerenin(h: isize) -> Option<Monitor> {
    bilgi(unsafe { MonitorFromWindow(h as HWND, MONITOR_DEFAULTTONEAREST) })
}

/// Noktaya en yakın ekran.
pub fn noktanin(x: i32, y: i32) -> Option<Monitor> {
    bilgi(unsafe { MonitorFromPoint(windows_sys::Win32::Foundation::POINT { x, y }, MONITOR_DEFAULTTONEAREST) })
}

/// Pencereyi görev çubuğunun üstünde kalan alana sığdırıp ortalar.
pub fn sigdir(h: isize) {
    use windows_sys::Win32::{
        Foundation::RECT,
        Graphics::Gdi::{GetMonitorInfoW, MonitorFromWindow, MONITORINFO, MONITOR_DEFAULTTONEAREST},
        UI::WindowsAndMessaging::{GetWindowRect, SetWindowPos, SWP_NOACTIVATE, SWP_NOZORDER},
    };
    unsafe {
        let mut r: RECT = std::mem::zeroed();
        let mut b: MONITORINFO = std::mem::zeroed();
        b.cbSize = size_of::<MONITORINFO>() as u32;
        if GetWindowRect(h as _, &mut r) == 0 || GetMonitorInfoW(MonitorFromWindow(h as _, MONITOR_DEFAULTTONEAREST), &mut b) == 0 {
            return;
        }
        let a = b.rcWork;
        let (w, y) = ((r.right - r.left).min(a.right - a.left), (r.bottom - r.top).min(a.bottom - a.top));
        SetWindowPos(h as _, std::ptr::null_mut(), a.left + (a.right - a.left - w) / 2, a.top + (a.bottom - a.top - y) / 2, w, y, SWP_NOACTIVATE | SWP_NOZORDER);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn siklik() {
        // 24 inç tam HD: 531 × 299 mm.
        assert!((sikligi_hesapla((1920, 1080), (531, 299)).unwrap() - 3.614).abs() < 0.01);
        // Dik çevrilmiş, boyu yatık bildirilmiş.
        assert!((sikligi_hesapla((1080, 1920), (531, 299)).unwrap() - 3.614).abs() < 0.01);
        // Boş ya da uydurma boylar.
        assert_eq!(sikligi_hesapla((1920, 1080), (0, 0)), None);
        assert_eq!(sikligi_hesapla((1920, 1080), (160, 160)), None);
    }

    #[test]
    fn en_az_bir_ekran_var() {
        let v = hepsi();
        assert!(!v.is_empty());
        assert!(v.iter().all(|m| m.alan.en() > 0 && m.px_mm > 0.5 && m.olcek >= 1.0));
    }
}
