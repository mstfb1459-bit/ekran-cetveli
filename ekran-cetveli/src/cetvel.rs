//! Ekrana yapışan cetvel: hep üstte durur, sürüklenir, uçlarından uzar, yan çevrilir.

use crate::{
    cekirdek::{Cekirdek, CetvelYeri},
    cizim::{self, Tuval, Yazilar},
    monitor,
    olcum::{Alan, Birim},
};
use corseus_ortak::{dil::iki, win::genis};
use std::{
    cell::RefCell,
    ptr::{null, null_mut},
    sync::{atomic::Ordering, Arc},
};
use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, WPARAM};
use windows_sys::Win32::Graphics::Gdi::ValidateRect;
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::*;
use windows_sys::Win32::UI::WindowsAndMessaging::*;

const SINIF: &str = "Corseus.EkranCetveli.Cetvel";
const CEVIR: &str = "\u{E7AD}";
const KAPAT: &str = "\u{E711}";

#[derive(Clone, Copy, PartialEq)]
enum Tut {
    Tasi,
    Bas,
    Son,
}

#[derive(Clone, Copy, PartialEq)]
enum Dugme {
    Cevir,
    Birim,
    Kapat,
}

struct Cetvel {
    c: Arc<Cekirdek>,
    h: HWND,
    yer: CetvelYeri,
    olcek: f32,
    px_mm: f32,
    birim: Birim,
    yazi: Yazilar,
    tuval: Tuval,
    tut: Option<(Tut, (i32, i32), CetvelYeri)>,
    dugmeler: Vec<(Alan, Dugme)>,
    /// Farenin cetvele düşen yeri (uç dışında `None`).
    isaret: Option<i32>,
    uzerinde: Option<Dugme>,
}

thread_local! {
    static ACIK_OLAN: RefCell<Option<Cetvel>> = const { RefCell::new(None) };
}

fn fare() -> (i32, i32) {
    let mut p = POINT { x: 0, y: 0 };
    unsafe {
        GetCursorPos(&mut p);
    }
    (p.x, p.y)
}

/// Çizgi aralığı (piksel), kaç çizgide bir sayı yazılacağı, orta çizgi, sayı katı.
pub fn cizelge(b: Birim, px_mm: f32) -> (f32, usize, usize, u32) {
    match b {
        Birim::Px => (10.0, 10, 5, 100),
        Birim::Cm => (px_mm, 10, 5, 1),
        Birim::Inc => (px_mm * 25.4 / 8.0, 8, 4, 1),
    }
}

fn kalinlik(dik: bool, olcek: f32) -> i32 {
    (if dik { 88.0 } else { 64.0 } * olcek).round() as i32
}

fn en_kisa(olcek: f32) -> i32 {
    (240.0 * olcek).round() as i32
}

fn boyut(y: CetvelYeri, olcek: f32) -> (i32, i32) {
    let k = kalinlik(y.dik, olcek);
    if y.dik { (k, y.uz) } else { (y.uz, k) }
}

/// Cetveli ekranın içinde tutar; çıkarılmış ekranda kalan cetvel kaybolmasın.
pub fn sigdir(mut y: CetvelYeri, e: Alan, olcek: f32) -> CetvelYeri {
    let boy = if y.dik { e.boy() } else { e.en() };
    y.uz = y.uz.clamp(en_kisa(olcek).min(boy), boy);
    let (en, yuk) = boyut(y, olcek);
    y.x = y.x.clamp(e.x0, (e.x1 - en).max(e.x0));
    y.y = y.y.clamp(e.y0, (e.y1 - yuk).max(e.y0));
    y
}

pub fn ac_kapat(c: &Arc<Cekirdek>) {
    if ACIK_OLAN.with(|s| s.borrow().is_some()) {
        kapat();
        return;
    }
    let f = fare();
    let ilk = c.cetvel_yeri();
    let bak = ilk.map_or(f, |y| {
        let (en, boy) = boyut(y, 1.0);
        (y.x + en / 2, y.y + boy / 2)
    });
    let Some(m) = monitor::noktanin(bak.0, bak.1) else { return };
    let e = m.alan;
    let yer = ilk.unwrap_or(CetvelYeri {
        x: e.x0 + e.en() / 5,
        y: e.y0 + e.boy() / 3,
        uz: e.en() * 3 / 5,
        dik: false,
    });
    let yer = sigdir(yer, e, m.olcek);
    let (en, boy) = boyut(yer, m.olcek);
    let Some(tuval) = Tuval::yeni(en, boy) else { return };
    unsafe {
        let ornek = GetModuleHandleW(null());
        let sinif = genis(SINIF);
        let wc = WNDCLASSW {
            lpfnWndProc: Some(islem),
            hInstance: ornek,
            hCursor: LoadCursorW(null_mut(), IDC_SIZEALL),
            lpszClassName: sinif.as_ptr(),
            ..std::mem::zeroed()
        };
        RegisterClassW(&wc);
        let h = CreateWindowExW(
            WS_EX_TOPMOST | WS_EX_TOOLWINDOW,
            sinif.as_ptr(),
            genis(iki("Cetvel", "Ruler")).as_ptr(),
            WS_POPUP,
            yer.x,
            yer.y,
            en,
            boy,
            null_mut(),
            null_mut(),
            ornek,
            null(),
        );
        if h.is_null() {
            return;
        }
        let mut s = Cetvel {
            c: c.clone(),
            h,
            yer,
            olcek: m.olcek,
            px_mm: c.px_mm(&m),
            birim: c.ayar().birim,
            yazi: Yazilar::yeni(m.olcek),
            tuval,
            tut: None,
            dugmeler: Vec::new(),
            isaret: None,
            uzerinde: None,
        };
        s.fareye_bak();
        s.ciz();
        ACIK_OLAN.with(|x| *x.borrow_mut() = Some(s));
        c.cetvel_acik.store(true, Ordering::Relaxed);
        ShowWindow(h, SW_SHOW);
        SetForegroundWindow(h);
        // Fare başka pencerenin üstündeyken de yeri izlenir.
        SetTimer(h, 1, 33, None);
    }
    c.ciz();
}

pub fn kapat() {
    let Some(s) = ACIK_OLAN.with(|s| s.try_borrow_mut().ok().and_then(|mut s| s.take())) else { return };
    s.c.cetvel_acik.store(false, Ordering::Relaxed);
    s.c.cetvel_kaydet(s.yer);
    unsafe {
        DestroyWindow(s.h);
    }
    s.c.ciz();
}

/// Dil, birim ya da ekran boyu ayarı değişti.
pub fn tazele() {
    ile(|s| {
        s.birim = s.c.ayar().birim;
        s.ekrana_uy();
        s.ciz();
    });
}

fn ile<R>(f: impl FnOnce(&mut Cetvel) -> R) -> Option<R> {
    ACIK_OLAN.with(|s| s.try_borrow_mut().ok().and_then(|mut s| s.as_mut().map(f)))
}

impl Cetvel {
    fn p(&self, x: f32) -> i32 {
        (x * self.olcek).round() as i32
    }

    /// Boy boyunca `u`, en boyunca `v` verilen kutu.
    fn kutu(&self, u0: i32, v0: i32, u1: i32, v1: i32) -> Alan {
        if self.yer.dik { Alan::yeni(v0, u0, v1, u1) } else { Alan::yeni(u0, v0, u1, v1) }
    }

    /// Farenin cetvel boyunca yeri değiştiyse `true`.
    fn fareye_bak(&mut self) -> bool {
        let f = fare();
        let u = if self.yer.dik { f.1 - self.yer.y } else { f.0 - self.yer.x };
        let yeni = (0..self.yer.uz).contains(&u).then_some(u);
        let ic = (f.0 - self.yer.x, f.1 - self.yer.y);
        let ustunde = self.dugmeler.iter().find(|d| d.0.icinde(ic)).map(|d| d.1);
        let degisti = yeni != self.isaret || ustunde != self.uzerinde;
        self.isaret = yeni;
        self.uzerinde = ustunde;
        degisti
    }

    /// Bulunduğu ekranın ölçeğini ve sıklığını alır, pencereyi yeni boya getirir.
    fn ekrana_uy(&mut self) {
        let (en, boy) = boyut(self.yer, self.olcek);
        if let Some(m) = monitor::noktanin(self.yer.x + en / 2, self.yer.y + boy / 2) {
            self.px_mm = self.c.px_mm(&m);
            if m.olcek != self.olcek {
                self.olcek = m.olcek;
                self.yazi = Yazilar::yeni(m.olcek);
            }
            if self.tut.is_none() {
                self.yer = sigdir(self.yer, m.alan, m.olcek);
            }
        }
        self.yerlestir();
    }

    fn yerlestir(&mut self) {
        let (en, boy) = boyut(self.yer, self.olcek);
        if (en, boy) != (self.tuval.en, self.tuval.boy) {
            if let Some(t) = Tuval::yeni(en, boy) {
                self.tuval = t;
            }
        }
        unsafe {
            SetWindowPos(self.h, null_mut(), self.yer.x, self.yer.y, en, boy, SWP_NOZORDER | SWP_NOACTIVATE | SWP_NOCOPYBITS);
        }
    }

    fn neresi(&self, p: (i32, i32)) -> Tut {
        let u = if self.yer.dik { p.1 } else { p.0 };
        let k = self.p(14.0);
        if u < k {
            Tut::Bas
        } else if u >= self.yer.uz - k {
            Tut::Son
        } else {
            Tut::Tasi
        }
    }

    fn surukle(&mut self) {
        let Some((t, b, ilk)) = self.tut else { return };
        let f = fare();
        let (dx, dy) = (f.0 - b.0, f.1 - b.1);
        let du = if ilk.dik { dy } else { dx };
        let kisa = en_kisa(self.olcek);
        let mut y = ilk;
        match t {
            Tut::Tasi => {
                y.x += dx;
                y.y += dy;
            }
            Tut::Son => y.uz = (ilk.uz + du).max(kisa),
            Tut::Bas => {
                y.uz = (ilk.uz - du).max(kisa);
                let kay = ilk.uz - y.uz;
                if ilk.dik {
                    y.y += kay;
                } else {
                    y.x += kay;
                }
            }
        }
        self.yer = y;
        self.ekrana_uy();
        self.fareye_bak();
        self.ciz();
    }

    fn cevir(&mut self) {
        // Ortası yerinde kalarak döner.
        let (en, boy) = boyut(self.yer, self.olcek);
        let o = (self.yer.x + en / 2, self.yer.y + boy / 2);
        self.yer.dik = !self.yer.dik;
        if let Some(m) = monitor::noktanin(o.0, o.1) {
            let sinir = if self.yer.dik { m.alan.boy() } else { m.alan.en() };
            self.yer.uz = self.yer.uz.min(sinir);
        }
        let (en, boy) = boyut(self.yer, self.olcek);
        self.yer.x = o.0 - en / 2;
        self.yer.y = o.1 - boy / 2;
        self.ekrana_uy();
        self.c.cetvel_kaydet(self.yer);
        self.fareye_bak();
        self.ciz();
    }

    fn birim_degis(&mut self) {
        self.birim = self.birim.sonraki();
        let b = self.birim;
        self.c.ayar_degis(|a| a.birim = b);
        self.ciz();
    }

    /// Doğru dönerse cetvel kapanır.
    fn yap(&mut self, d: Dugme) -> bool {
        match d {
            Dugme::Cevir => self.cevir(),
            Dugme::Birim => self.birim_degis(),
            Dugme::Kapat => return true,
        }
        false
    }

    fn tus(&mut self, t: u16, shift: bool) -> bool {
        let a = if shift { 10 } else { 1 };
        match t {
            VK_ESCAPE => return true,
            VK_SPACE => self.cevir(),
            0x42 => self.birim_degis(),
            VK_LEFT | VK_RIGHT | VK_UP | VK_DOWN => {
                match t {
                    VK_LEFT => self.yer.x -= a,
                    VK_RIGHT => self.yer.x += a,
                    VK_UP => self.yer.y -= a,
                    _ => self.yer.y += a,
                }
                self.ekrana_uy();
                self.fareye_bak();
                self.ciz();
            }
            _ => {}
        }
        false
    }

    fn ciz(&mut self) {
        let (uz, dik) = (self.yer.uz, self.yer.dik);
        let kal = kalinlik(dik, self.olcek);
        let ince = self.p(1.0).max(1);
        self.tuval.dolgu(self.tuval.tam(), cizim::zemin(), 1.0);
        // Kenarlık yalnız ölçen kenarda bakırdır.
        self.tuval.dolgu(self.kutu(0, kal - ince, uz, kal), cizim::kenar(), 1.0);
        self.tuval.dolgu(self.kutu(0, 0, ince, kal), cizim::bakir(), 1.0);
        self.tuval.dolgu(self.kutu(uz - ince, 0, uz, kal), cizim::bakir(), 1.0);
        self.tuval.dolgu(self.kutu(0, 0, uz, ince), cizim::bakir(), 1.0);

        let (adim, sayi, orta, kat) = cizelge(self.birim, self.px_mm);
        let mut i = 1;
        while (i as f32 * adim).round() as i32 + ince < uz {
            let u = (i as f32 * adim).round() as i32;
            let (boy, renk) = if i % sayi == 0 {
                (16.0, cizim::parlama())
            } else if i % orta == 0 {
                (11.0, cizim::acik())
            } else {
                (6.0, cizim::sonuk())
            };
            self.tuval.dolgu(self.kutu(u, 0, u + ince, self.p(boy)), renk, 1.0);
            if i % sayi == 0 {
                let m = ((i / sayi) as u32 * kat).to_string();
                let (en, yb) = self.tuval.yazi_boyu(self.yazi.kucuk, &m);
                let yari = if dik { yb } else { en } / 2;
                // Uca değen sayı yarım görünmesin.
                if u + yari + ince * 2 < uz {
                    if dik {
                        self.tuval.yaz(self.yazi.kucuk, self.p(20.0), u - yari, &m, cizim::yazi());
                    } else {
                        self.tuval.yaz(self.yazi.kucuk, u - yari, self.p(17.0), &m, cizim::yazi());
                    }
                }
            }
            i += 1;
        }
        if let Some(u) = self.isaret {
            self.tuval.dolgu(self.kutu(u, 0, u + ince, kal), cizim::acik(), 0.9);
        }
        self.dugmeleri_ciz(kal);
        self.boy_yazisi(kal);
        self.tuval.kirli.clear();
        self.tuval.goster(self.h, &[self.tuval.tam()]);
    }

    fn dugmeleri_ciz(&mut self, kal: i32) {
        let uz = self.yer.uz;
        let (b, ara) = (self.p(24.0), self.p(4.0));
        let v1 = kal - self.p(5.0);
        // Birim düğmesi yazı taşıdığı için yatay cetvelde daha geniştir.
        let genis_b = if self.yer.dik { b } else { self.p(38.0) };
        let mut u = uz - self.p(18.0);
        self.dugmeler.clear();
        for d in [Dugme::Kapat, Dugme::Birim, Dugme::Cevir] {
            let en = if d == Dugme::Birim { genis_b } else { b };
            let v0 = v1 - if self.yer.dik { self.p(34.0) } else { b };
            let a = self.kutu(u - en, v0, u, v1);
            self.dugmeler.push((a, d));
            u -= en + ara;
            let ust = self.uzerinde == Some(d);
            self.tuval.kutu(a, 6.0 * self.olcek, if ust { cizim::bakir() } else { cizim::dugme() }, 1.0, (!ust).then_some(cizim::kenar()));
            let (f, m) = match d {
                Dugme::Kapat => (self.yazi.simge, KAPAT),
                Dugme::Cevir => (self.yazi.simge, CEVIR),
                Dugme::Birim => (self.yazi.kucuk, self.birim.ad()),
            };
            self.tuval.yaz_orta(f, (a.x0 + a.x1) / 2, (a.y0 + a.y1) / 2, m, if ust { cizim::ustu() } else { cizim::parlama() });
        }
    }

    fn boy_yazisi(&mut self, kal: i32) {
        let toplam = self.birim.yaz(self.yer.uz as f32, self.px_mm);
        let isaret = self.isaret.map(|u| self.birim.yaz(u as f32, self.px_mm));
        if self.yer.dik {
            let x = kal - self.p(5.0) - self.p(17.0);
            let mut y = self.p(26.0);
            for (m, r) in [(Some(toplam), cizim::yazi()), (Some(self.birim.ad().into()), cizim::sonuk()), (isaret, cizim::acik())] {
                if let Some(m) = m {
                    self.tuval.yaz_orta(self.yazi.kucuk, x, y, &m, r);
                }
                y += self.p(17.0);
            }
        } else {
            let y = kal - self.p(5.0) - self.p(12.0);
            let m = format!("{toplam} {}", self.birim.ad());
            let x = self.p(18.0);
            let (en, boy) = self.tuval.yazi_boyu(self.yazi.orta, &m);
            self.tuval.yaz(self.yazi.orta, x, y - boy / 2, &m, cizim::yazi());
            if let Some(i) = isaret {
                self.tuval.yaz(self.yazi.orta, x + en + self.p(16.0), y - boy / 2, &i, cizim::acik());
            }
        }
    }
}

unsafe extern "system" fn islem(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    let nokta = || ((l & 0xFFFF) as i16 as i32, ((l >> 16) & 0xFFFF) as i16 as i32);
    match m {
        WM_ERASEBKGND => return 1,
        WM_PAINT => {
            ValidateRect(h, null());
            ile(|s| s.tuval.goster(s.h, &[s.tuval.tam()]));
            return 0;
        }
        WM_TIMER => {
            ile(|s| {
                if s.tut.is_none() && s.fareye_bak() {
                    s.ciz();
                }
            });
            return 0;
        }
        WM_SETCURSOR => {
            let f = fare();
            let i = ile(|s| {
                let p = (f.0 - s.yer.x, f.1 - s.yer.y);
                if s.dugmeler.iter().any(|d| d.0.icinde(p)) {
                    IDC_HAND
                } else if s.neresi(p) == Tut::Tasi {
                    IDC_SIZEALL
                } else if s.yer.dik {
                    IDC_SIZENS
                } else {
                    IDC_SIZEWE
                }
            })
            .unwrap_or(IDC_ARROW);
            SetCursor(LoadCursorW(null_mut(), i));
            return 1;
        }
        WM_LBUTTONDOWN => {
            let kapan = ile(|s| {
                let p = nokta();
                if let Some(d) = s.dugmeler.iter().find(|d| d.0.icinde(p)).map(|d| d.1) {
                    return s.yap(d);
                }
                s.tut = Some((s.neresi(p), fare(), s.yer));
                false
            });
            if kapan == Some(true) {
                kapat();
            } else {
                SetCapture(h);
            }
            return 0;
        }
        WM_MOUSEMOVE => {
            ile(|s| {
                if s.tut.is_some() {
                    s.surukle();
                }
            });
            return 0;
        }
        WM_LBUTTONUP | WM_CAPTURECHANGED => {
            if m == WM_LBUTTONUP {
                ReleaseCapture();
            }
            ile(|s| {
                if s.tut.take().is_some() {
                    s.ekrana_uy();
                    s.ciz();
                    s.c.cetvel_kaydet(s.yer);
                }
            });
            return 0;
        }
        WM_KEYDOWN => {
            let shift = GetKeyState(VK_SHIFT as i32) < 0;
            if ile(|s| s.tus(w as u16, shift)) == Some(true) {
                kapat();
            }
            return 0;
        }
        WM_KEYUP => {
            ile(|s| s.c.cetvel_kaydet(s.yer));
            return 0;
        }
        WM_DISPLAYCHANGE => {
            tazele();
            return 0;
        }
        WM_CLOSE => {
            kapat();
            return 0;
        }
        _ => {}
    }
    DefWindowProcW(h, m, w, l)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cizelge_gercek_olcuyu_verir() {
        // Her birimde sayılı çizgi, o birimin kendisi kadar uzakta olmalı.
        for b in [Birim::Cm, Birim::Inc] {
            let (adim, sayi, _, kat) = cizelge(b, 3.78);
            assert!((adim * sayi as f32 - b.piksel(3.78) * kat as f32).abs() < 0.001);
        }
        let (adim, sayi, _, kat) = cizelge(Birim::Px, 3.78);
        assert_eq!(adim * sayi as f32, kat as f32);
    }

    #[test]
    fn cetvel_ekranda_kalir() {
        let e = Alan::yeni(0, 0, 1920, 1080);
        let y = sigdir(CetvelYeri { x: 5000, y: -900, uz: 9000, dik: false }, e, 1.0);
        assert_eq!((y.x, y.y, y.uz), (0, 0, 1920));
        let y = sigdir(CetvelYeri { x: 5000, y: 900, uz: 10, dik: true }, e, 1.0);
        assert_eq!((y.x, y.uz), (1920 - 88, 240));
        assert!(y.y + y.uz <= 1080);
    }
}
