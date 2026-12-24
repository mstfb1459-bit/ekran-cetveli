//! Windows işleri: koyu başlık, göster/gizle, tek kopya, açılışta başlatma.

use std::path::PathBuf;
use std::ptr::{null, null_mut};
use windows_sys::Win32::Foundation::{GetLastError, ERROR_ALREADY_EXISTS, HWND};
use windows_sys::Win32::Graphics::Dwm::DwmSetWindowAttribute;
use windows_sys::Win32::System::Registry::*;
use windows_sys::Win32::System::Threading::CreateMutexW;
use windows_sys::Win32::UI::Controls::Dialogs::*;
use windows_sys::Win32::UI::WindowsAndMessaging::*;

pub fn genis(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

/// eframe penceresinin Windows tutamacı (0: yok).
pub fn tutamac(p: &impl raw_window_handle::HasWindowHandle) -> isize {
    match p.window_handle().map(|h| h.as_raw()) {
        Ok(raw_window_handle::RawWindowHandle::Win32(h)) => h.hwnd.get(),
        _ => 0,
    }
}

static BASLIK: std::sync::atomic::AtomicIsize = std::sync::atomic::AtomicIsize::new(0);

/// Başlık çubuğunu uygulamanın zemin rengine uydurur.
pub fn baslik(h: isize) {
    BASLIK.store(h, std::sync::atomic::Ordering::Relaxed);
    let z = crate::ton::zemin();
    let koyu = crate::ton::koyu_mu() as i32;
    let renk = u32::from_le_bytes([z.r(), z.g(), z.b(), 0]);
    unsafe {
        DwmSetWindowAttribute(h as HWND, 20, (&raw const koyu).cast(), 4);
        // Windows 11 başlık rengi; Windows 10 bu isteği yok sayar.
        DwmSetWindowAttribute(h as HWND, 35, (&raw const renk).cast(), 4);
    }
}

/// Renk değişince açık pencerenin başlığını da hemen yeniler.
pub fn baslik_yenile() {
    let h = BASLIK.load(std::sync::atomic::Ordering::Relaxed);
    if h == 0 {
        return;
    }
    baslik(h);
    unsafe {
        // Windows 10 yeni rengi ancak başlık yeniden çizilince gösterir.
        let on = (GetForegroundWindow() == h as HWND) as usize;
        DefWindowProcW(h as HWND, WM_NCACTIVATE, 1 - on, 0);
        DefWindowProcW(h as HWND, WM_NCACTIVATE, on, 0);
    }
}

pub fn gizle(h: isize) {
    unsafe {
        ShowWindow(h as HWND, SW_HIDE);
    }
}

pub fn one_getir(h: isize) {
    unsafe {
        let h = h as HWND;
        ShowWindow(h, if IsIconic(h) != 0 { SW_RESTORE } else { SW_SHOW });
        SetForegroundWindow(h);
    }
}

/// Pencereyi diğerlerinin üstünde tutar ya da bırakır. Zaten öyleyse iş yapmaz,
/// bu yüzden her karede çağrılabilir.
pub fn hep_ustte(h: isize, acik: bool) {
    unsafe {
        let h = h as HWND;
        // Pencere arkadayken Windows ilk isteği yutabiliyor; tutana kadar birkaç kez denenir.
        for _ in 0..4 {
            if (GetWindowLongW(h, GWL_EXSTYLE) as u32 & WS_EX_TOPMOST != 0) == acik {
                break;
            }
            let yer = if acik { HWND_TOPMOST } else { HWND_NOTOPMOST };
            SetWindowPos(h, yer, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_NOOWNERZORDER);
        }
    }
}

/// Pencere ekranda mı (gizli ya da simge durumunda değil).
pub fn gorunur(h: isize) -> bool {
    unsafe { IsWindowVisible(h as HWND) != 0 && IsIconic(h as HWND) == 0 }
}

/// Aynı program ikinci kez açılırsa `false` döner ve açık olanı öne çağırır.
pub fn tek_kopya(ad: &str) -> bool {
    unsafe {
        let m = CreateMutexW(null(), 0, genis(&format!("Local\\Corseus.{ad}")).as_ptr());
        if !m.is_null() && GetLastError() == ERROR_ALREADY_EXISTS {
            let h = FindWindowW(genis(&crate::tepsi::sinif(ad)).as_ptr(), null());
            if !h.is_null() {
                let mut pid = 0;
                GetWindowThreadProcessId(h, &mut pid);
                AllowSetForegroundWindow(pid);
                PostMessageW(h, crate::tepsi::WM_ONE_GEL, 0, 0);
            }
            return false;
        }
        // Tutamaç bilerek kapatılmaz: program yaşadıkça kilit durur.
        true
    }
}

/// Uygulamanın veri klasörü: `%LOCALAPPDATA%\Corseus\<ad>`.
/// `CORSEUS_VERI` verilirse orası kullanılır (gerçek kayıtlara dokunmadan deneme için).
pub fn veri_klasoru(ad: &str) -> PathBuf {
    if let Some(k) = std::env::var_os("CORSEUS_VERI") {
        return PathBuf::from(k).join(ad);
    }
    std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir)
        .join("Corseus")
        .join(ad)
}

const CALISTIR: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Run";

/// Program Windows açılışında kendiliğinden başlıyor mu.
pub fn acilista_mi(ad: &str) -> bool {
    unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            genis(CALISTIR).as_ptr(),
            genis(&format!("Corseus {ad}")).as_ptr(),
            RRF_RT_REG_SZ,
            null_mut(),
            null_mut(),
            null_mut(),
        ) == 0
    }
}

pub fn acilista_yap(ad: &str, acik: bool) -> Result<(), String> {
    let (yol, deger) = (genis(CALISTIR), genis(&format!("Corseus {ad}")));
    let kod = unsafe {
        if acik {
            let exe = std::env::current_exe().map_err(|e| crate::ikif!("Programın yeri bulunamadı: {e}", "Could not find the program file: {e}"))?;
            let v = genis(&format!("\"{}\" --tepside", exe.display()));
            RegSetKeyValueW(
                HKEY_CURRENT_USER,
                yol.as_ptr(),
                deger.as_ptr(),
                REG_SZ,
                v.as_ptr().cast(),
                (v.len() * 2) as u32,
            )
        } else {
            RegDeleteKeyValueW(HKEY_CURRENT_USER, yol.as_ptr(), deger.as_ptr())
        }
    };
    // 2: zaten yoktu.
    if kod == 0 || (!acik && kod == 2) {
        Ok(())
    } else {
        Err(crate::ikif!("Windows açılış ayarı değişmedi (kod {kod}).", "The Windows startup setting did not change (code {kod})."))
    }
}

/// "Farklı kaydet" penceresi. Vazgeçilirse `None`. Pencereyi kilitlememek
/// için arka iş parçacığından çağrılmalı.
pub fn kaydet_penceresi(sahip: isize, baslik: &str, ad: &str, tur: &str, uzanti: &str) -> Option<PathBuf> {
    let mut yol = vec![0u16; 1024];
    for (h, k) in yol.iter_mut().zip(ad.encode_utf16()) {
        *h = k;
    }
    let suz = genis(&format!("{tur}\0*.{uzanti}\0"));
    let (baslik, uz) = (genis(baslik), genis(uzanti));
    unsafe {
        let mut o: OPENFILENAMEW = std::mem::zeroed();
        o.lStructSize = std::mem::size_of::<OPENFILENAMEW>() as u32;
        o.hwndOwner = sahip as HWND;
        o.lpstrFilter = suz.as_ptr();
        o.lpstrFile = yol.as_mut_ptr();
        o.nMaxFile = yol.len() as u32;
        o.lpstrTitle = baslik.as_ptr();
        o.lpstrDefExt = uz.as_ptr();
        o.Flags = OFN_OVERWRITEPROMPT | OFN_PATHMUSTEXIST | OFN_NOCHANGEDIR | OFN_HIDEREADONLY;
        if GetSaveFileNameW(&mut o) == 0 {
            return None;
        }
    }
    let son = yol.iter().position(|c| *c == 0).unwrap_or(yol.len());
    Some(PathBuf::from(String::from_utf16_lossy(&yol[..son])))
}

/// Pencere hiç açılamadığında son çare: Windows'un kendi uyarı kutusu.
pub fn hata_kutusu(baslik: &str, metin: &str) {
    unsafe {
        MessageBoxW(null_mut(), genis(metin).as_ptr(), genis(baslik).as_ptr(), MB_OK | MB_ICONERROR);
    }
}
