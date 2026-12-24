//! Ekran üstü pencerelerin çizimi: bellekte bir resim, yumuşak kenarlı kutu ve çizgi, GDI yazısı.

use crate::olcum::Alan;
use corseus_ortak::{ton, win::genis};
use std::ptr::{null, null_mut};
use windows_sys::Win32::Foundation::{HWND, SIZE};
use windows_sys::Win32::Graphics::Gdi::*;

/// Kullanıcı renk seçmediyse katmanın kendi rengi, seçtiyse onun takımı.
macro_rules! renkler {
    ($($ad:ident $ilk:literal $ton:ident),*) => { $(pub fn $ad() -> u32 { if ton::ozel() { ton::sayi(ton::$ton()) } else { $ilk } })* };
}
renkler!(
    zemin 0x1E1510 kart, kenar 0x5A3A28 kenar, yazi 0xF7EBE1 yazi, sonuk 0xB8A090 sonuk, bakir 0xD9531E bakir,
    acik 0xF28C38 acik, parlama 0xFFD0A0 parlama, dugme 0x2C1F18 kart2, uzeri 0x4A2A18 koyu, ustu 0xFFFFFF ustu
);

/// Ekrandaki çizgilerin dış çizgisi: çizgi koyuysa açık, açıksa koyu.
pub fn dis() -> u32 {
    if ton::ozel() && ton::karsitlik(ton::acik(), ton::renk(0x140A05)) < 4.0 { 0xFFFFFF } else { 0x140A05 }
}

pub fn karistir(a: u32, b: u32, t: f32) -> u32 {
    let t = (t.clamp(0.0, 1.0) * 256.0) as u32;
    let k = |s: u32| (((a >> s) & 255) * (256 - t) + ((b >> s) & 255) * t) >> 8;
    k(16) << 16 | k(8) << 8 | k(0)
}

/// Bir ekran ölçeği için yazı tipleri.
pub struct Yazilar {
    pub buyuk: HFONT,
    pub orta: HFONT,
    pub kucuk: HFONT,
    pub simge: HFONT,
}

impl Yazilar {
    pub fn yeni(olcek: f32) -> Yazilar {
        let f = |ad: &str, pt: f32, kalin: i32| unsafe {
            CreateFontW(
                -(pt * olcek).round() as i32,
                0,
                0,
                0,
                kalin,
                0,
                0,
                0,
                DEFAULT_CHARSET as u32,
                OUT_DEFAULT_PRECIS as u32,
                CLIP_DEFAULT_PRECIS as u32,
                ANTIALIASED_QUALITY as u32,
                0,
                genis(ad).as_ptr(),
            )
        };
        Yazilar {
            buyuk: f("Segoe UI Semibold", 19.0, 600),
            orta: f("Segoe UI Semibold", 14.0, 600),
            kucuk: f("Segoe UI", 12.5, 400),
            simge: f("Segoe MDL2 Assets", 14.0, 400),
        }
    }
}

impl Drop for Yazilar {
    fn drop(&mut self) {
        for f in [self.buyuk, self.orta, self.kucuk, self.simge] {
            unsafe {
                DeleteObject(f);
            }
        }
    }
}

/// Bellekteki resim (0x00RRGGBB). GDI yazısı da doğrudan buna yazar.
pub struct Tuval {
    dc: HDC,
    resim: HBITMAP,
    eski: HGDIOBJ,
    veri: *mut u32,
    pub en: i32,
    pub boy: i32,
    /// Son çizimde dokunulan yerler; bir sonrakinde yalnız bunlar tazelenir.
    pub kirli: Vec<Alan>,
}

impl Tuval {
    pub fn yeni(en: i32, boy: i32) -> Option<Tuval> {
        if en <= 0 || boy <= 0 {
            return None;
        }
        unsafe {
            let dc = CreateCompatibleDC(null_mut());
            let mut b: BITMAPINFO = std::mem::zeroed();
            b.bmiHeader.biSize = std::mem::size_of::<BITMAPINFOHEADER>() as u32;
            b.bmiHeader.biWidth = en;
            b.bmiHeader.biHeight = -boy;
            b.bmiHeader.biPlanes = 1;
            b.bmiHeader.biBitCount = 32;
            b.bmiHeader.biCompression = BI_RGB;
            let mut veri = null_mut();
            let resim = CreateDIBSection(dc, &b, DIB_RGB_COLORS, &mut veri, null_mut(), 0);
            if resim.is_null() || veri.is_null() {
                DeleteDC(dc);
                return None;
            }
            let eski = SelectObject(dc, resim);
            SetBkMode(dc, TRANSPARENT as i32);
            Some(Tuval { dc, resim, eski, veri: veri.cast(), en, boy, kirli: Vec::new() })
        }
    }

    /// Ekranın o anki görüntüsünü alır.
    pub fn ekrani_al(&mut self, x: i32, y: i32) -> bool {
        unsafe {
            let e = GetDC(null_mut());
            let ok = BitBlt(self.dc, 0, 0, self.en, self.boy, e, x, y, SRCCOPY | CAPTUREBLT) != 0;
            ReleaseDC(null_mut(), e);
            GdiFlush();
            ok
        }
    }

    pub fn dilim(&self) -> &[u32] {
        unsafe { std::slice::from_raw_parts(self.veri, (self.en * self.boy) as usize) }
    }

    pub fn dilim_mut(&mut self) -> &mut [u32] {
        unsafe { std::slice::from_raw_parts_mut(self.veri, (self.en * self.boy) as usize) }
    }

    /// Verilen parçaları pencereye basar.
    pub fn goster(&self, h: HWND, parcalar: &[Alan]) {
        unsafe {
            let d = GetDC(h);
            for p in parcalar {
                BitBlt(d, p.x0, p.y0, p.en(), p.boy(), self.dc, p.x0, p.y0, SRCCOPY);
            }
            ReleaseDC(h, d);
            // Basma işi bitmeden aynı resme yeniden yazılmasın.
            GdiFlush();
        }
    }

    pub fn tam(&self) -> Alan {
        Alan::yeni(0, 0, self.en, self.boy)
    }

    /// Parçayı aynı boydaki temiz resimden geri koyar.
    pub fn tazele(&mut self, temiz: &Tuval, a: Alan) {
        let a = self.kirp(a);
        let en = self.en as usize;
        for y in a.y0..a.y1 {
            let (b, s) = (y as usize * en + a.x0 as usize, y as usize * en + a.x1 as usize);
            self.dilim_mut()[b..s].copy_from_slice(&temiz.dilim()[b..s]);
        }
    }

    fn kirlet(&mut self, a: Alan) {
        let a = self.kirp(a);
        if a.en() > 0 && a.boy() > 0 {
            self.kirli.push(a);
        }
    }

    fn kirp(&self, a: Alan) -> Alan {
        Alan { x0: a.x0.max(0), y0: a.y0.max(0), x1: a.x1.min(self.en), y1: a.y1.min(self.boy) }
    }

    #[inline]
    fn kat(&mut self, x: i32, y: i32, renk: u32, t: f32) {
        if x >= 0 && y >= 0 && x < self.en && y < self.boy && t > 0.0 {
            unsafe {
                let p = self.veri.add((y * self.en + x) as usize);
                *p = karistir(*p, renk, t);
            }
        }
    }

    pub fn dolgu(&mut self, a: Alan, renk: u32, t: f32) {
        self.kirlet(a);
        let a = self.kirp(a);
        for y in a.y0..a.y1 {
            for x in a.x0..a.x1 {
                self.kat(x, y, renk, t);
            }
        }
    }

    /// Büyüteç karesi: dolu renk, sağında ve altında ince ayırıcı.
    pub fn hucre(&mut self, a: Alan, renk: u32, cizgi: u32) {
        let k = self.kirp(a);
        let en = self.en as usize;
        for y in k.y0..k.y1 {
            for x in k.x0..k.x1 {
                let r = if x == a.x1 - 1 || y == a.y1 - 1 { cizgi } else { renk };
                self.dilim_mut()[y as usize * en + x as usize] = r;
            }
        }
    }

    /// Kenarlığı seçimin hemen dışına çizer; ölçülen piksellerin üstü kapanmaz.
    pub fn cerceve(&mut self, a: Alan, k: i32, renk: u32) {
        for q in [
            Alan::yeni(a.x0 - k, a.y0 - k, a.x1 + k, a.y0),
            Alan::yeni(a.x0 - k, a.y1, a.x1 + k, a.y1 + k),
            Alan::yeni(a.x0 - k, a.y0, a.x0, a.y1),
            Alan::yeni(a.x1, a.y0, a.x1 + k, a.y1),
        ] {
            self.dolgu(q, renk, 1.0);
        }
    }

    /// Yuvarlak köşeli kutu; kenarları yumuşak.
    pub fn kutu(&mut self, a: Alan, r: f32, renk: u32, t: f32, kenar: Option<u32>) {
        let (cx, cy) = ((a.x0 + a.x1) as f32 * 0.5, (a.y0 + a.y1) as f32 * 0.5);
        let (yx, yy) = (a.en() as f32 * 0.5 - r, a.boy() as f32 * 0.5 - r);
        self.kirlet(a);
        let k = self.kirp(a);
        for y in k.y0..k.y1 {
            for x in k.x0..k.x1 {
                let dx = (x as f32 + 0.5 - cx).abs() - yx;
                let dy = (y as f32 + 0.5 - cy).abs() - yy;
                // Kenara işaretli uzaklık: içerisi eksi.
                let u = dx.max(0.0).hypot(dy.max(0.0)) + dx.max(dy).min(0.0) - r;
                let ort = (0.5 - u).clamp(0.0, 1.0);
                if ort <= 0.0 {
                    continue;
                }
                self.kat(x, y, renk, t * ort);
                if let Some(ke) = kenar {
                    self.kat(x, y, ke, ort * (u + 1.7).clamp(0.0, 1.0));
                }
            }
        }
    }

    /// Yumuşak kenarlı çizgi; uçlar piksel ortasıdır.
    pub fn cizgi(&mut self, a: (i32, i32), b: (i32, i32), kalin: f32, renk: u32) {
        let (dx, dy) = ((b.0 - a.0) as f32, (b.1 - a.1) as f32);
        let uz = dx.hypot(dy);
        let y = kalin * 0.5;
        let nokta = |t: &mut Tuval, x: i32, yy: i32| {
            let (px, py) = ((x - a.0) as f32, (yy - a.1) as f32);
            let k = if uz > 0.0 { ((px * dx + py * dy) / (uz * uz)).clamp(0.0, 1.0) } else { 0.0 };
            let u = (px - dx * k).hypot(py - dy * k);
            t.kat(x, yy, renk, (y + 0.5 - u).clamp(0.0, 1.0));
        };
        let pay = kalin.ceil() as i32 + 1;
        let genis_pay = pay * 3;
        self.kirlet(Alan::yeni(a.0.min(b.0) - genis_pay, a.1.min(b.1) - genis_pay, a.0.max(b.0) + genis_pay, a.1.max(b.1) + genis_pay));
        // Uzun eksen boyunca yürür; ekran boyu çizgide de birkaç bin piksele dokunur.
        if dx.abs() >= dy.abs() {
            let e = if dx == 0.0 { 0.0 } else { dy / dx };
            for x in (a.0.min(b.0) - pay).max(0)..=(a.0.max(b.0) + pay).min(self.en - 1) {
                let m = a.1 + ((x - a.0) as f32 * e).round() as i32;
                for yy in m - pay * 2..=m + pay * 2 {
                    nokta(self, x, yy);
                }
            }
        } else {
            let e = dx / dy;
            for yy in (a.1.min(b.1) - pay).max(0)..=(a.1.max(b.1) + pay).min(self.boy - 1) {
                let m = a.0 + ((yy - a.1) as f32 * e).round() as i32;
                for x in m - pay * 2..=m + pay * 2 {
                    nokta(self, x, yy);
                }
            }
        }
    }

    pub fn yazi_boyu(&self, f: HFONT, s: &str) -> (i32, i32) {
        let w: Vec<u16> = s.encode_utf16().collect();
        let mut b = SIZE { cx: 0, cy: 0 };
        unsafe {
            SelectObject(self.dc, f);
            GetTextExtentPoint32W(self.dc, w.as_ptr(), w.len() as i32, &mut b);
        }
        (b.cx, b.cy)
    }

    /// Sol üst köşesinden yazar.
    pub fn yaz(&mut self, f: HFONT, x: i32, y: i32, s: &str, renk: u32) {
        let (en, boy) = self.yazi_boyu(f, s);
        self.kirlet(Alan::yeni(x - 3, y, x + en + 3, y + boy));
        let w: Vec<u16> = s.encode_utf16().collect();
        unsafe {
            SelectObject(self.dc, f);
            SetTextColor(self.dc, (renk & 0xFF) << 16 | (renk & 0xFF00) | (renk >> 16) & 0xFF);
            ExtTextOutW(self.dc, x, y, 0, null(), w.as_ptr(), w.len() as u32, null());
            // Sonraki piksel işlemleri yazıyı da görsün.
            GdiFlush();
        }
    }

    pub fn yaz_orta(&mut self, f: HFONT, x: i32, y: i32, s: &str, renk: u32) {
        let (en, boy) = self.yazi_boyu(f, s);
        self.yaz(f, x - en / 2, y - boy / 2, s, renk);
    }
}

impl Drop for Tuval {
    fn drop(&mut self) {
        unsafe {
            SelectObject(self.dc, self.eski);
            DeleteObject(self.resim);
            DeleteDC(self.dc);
        }
    }
}
