//! Ekran üstü ölçüm: ekran dondurulur, üstünde alan ve çizgi ölçülür ya da renk alınır.
//! Görüntü yalnız bellekte durur; ölçüm kapanınca silinir.

use crate::{
    cekirdek::Cekirdek,
    cizim::{self, karistir, Tuval, Yazilar},
    monitor::{self, Monitor},
    olcum::{hizala, kenar_bul, renk_adi, Alan, Bicim, Birim, Olcu, Sekil},
};
use corseus_ortak::{dil::iki, ikif, win::genis};
use std::{cell::RefCell, ptr::null, ptr::null_mut, sync::Arc};
use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, WPARAM};
use windows_sys::Win32::Graphics::Dwm::{DwmFlush, DwmSetWindowAttribute, DWMWA_TRANSITIONS_FORCEDISABLED};
use windows_sys::Win32::Graphics::Gdi::{InvalidateRect, ValidateRect};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::*;
use windows_sys::Win32::UI::WindowsAndMessaging::*;

const SINIF: &str = "Corseus.EkranCetveli.Secici";
const SAYAC_KAPAN: usize = 1;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Mod {
    Alan,
    Cizgi,
    Renk,
}

#[derive(Clone, Copy, PartialEq)]
enum Son {
    Kutu(Alan),
    Cizgi((i32, i32), (i32, i32)),
}

#[derive(Clone, Copy, PartialEq)]
enum Dugme {
    Mod(Mod),
    Birim,
    Kapat,
}

struct Secici {
    c: Arc<Cekirdek>,
    h: HWND,
    /// Bütün ekranların sol üst köşesi; içeride her şey buna göredir.
    bas_nokta: (i32, i32),
    resim: Tuval,
    tuval: Tuval,
    ekranlar: Vec<Monitor>,
    ekran: usize,
    yazi: Yazilar,
    mod_: Mod,
    birim: Birim,
    bicim: Bicim,
    oto_kenar: bool,
    buyutec: bool,
    hosgoru: u32,
    fare: (i32, i32),
    bas: Option<(i32, i32)>,
    basili: bool,
    shift: bool,
    son: Option<Son>,
    kopyalandi: bool,
    /// Kapanış sayacı işliyor; yeni tıklama alınmaz.
    kapaniyor: bool,
    altta: bool,
    cubuk: Alan,
    dugmeler: Vec<(Alan, Dugme)>,
    tam: bool,
    pencereden: bool,
}

thread_local! {
    static ACIK_OLAN: RefCell<Option<Secici>> = const { RefCell::new(None) };
}

/// Seçiciyi açar; zaten açıksa yalnız aracı değiştirir. Yalnız araç iş parçacığından çağrılır.
pub fn ac(c: &Arc<Cekirdek>, m: Mod, pencereden: bool, bekle: bool) -> bool {
    let acik = ACIK_OLAN.with(|s| {
        let mut s = s.borrow_mut();
        if let Some(s) = s.as_mut() {
            s.mod_sec(m);
            true
        } else {
            false
        }
    });
    if acik {
        return true;
    }
    if bekle {
        // Program penceresi ya da menü ekrandan tamamen silinsin; Windows menüyü yavaşça soldurur.
        std::thread::sleep(std::time::Duration::from_millis(if pencereden { 180 } else { 400 }));
    }
    unsafe {
        DwmFlush();
    }
    let mut ekranlar = monitor::hepsi();
    let Some(ilk) = ekranlar.first() else { return false };
    let t = ekranlar.iter().fold(ilk.alan, |t, m| {
        Alan::yeni(t.x0.min(m.alan.x0), t.y0.min(m.alan.y0), t.x1.max(m.alan.x1), t.y1.max(m.alan.y1))
    });
    for m in &mut ekranlar {
        m.px_mm = c.px_mm(m);
        m.alan = Alan::yeni(m.alan.x0 - t.x0, m.alan.y0 - t.y0, m.alan.x1 - t.x0, m.alan.y1 - t.y0);
    }
    let (Some(mut resim), Some(mut tuval)) = (Tuval::yeni(t.en(), t.boy()), Tuval::yeni(t.en(), t.boy())) else { return false };
    if !resim.ekrani_al(t.x0, t.y0) {
        return false;
    }
    for p in resim.dilim_mut() {
        *p &= 0xFF_FFFF;
    }
    tuval.dilim_mut().copy_from_slice(resim.dilim());

    unsafe {
        let ornek = GetModuleHandleW(null());
        let sinif = genis(SINIF);
        let wc = WNDCLASSW {
            lpfnWndProc: Some(islem),
            hInstance: ornek,
            hCursor: LoadCursorW(null_mut(), IDC_CROSS),
            lpszClassName: sinif.as_ptr(),
            ..std::mem::zeroed()
        };
        // İkinci açılışta sınıf zaten vardır; sonuç bilerek yok sayılır.
        RegisterClassW(&wc);
        let ad = genis(iki("Ekran Cetveli ölçüm ekranı", "Screen Ruler measuring screen"));
        let h = CreateWindowExW(
            WS_EX_TOPMOST | WS_EX_TOOLWINDOW,
            sinif.as_ptr(),
            ad.as_ptr(),
            WS_POPUP,
            t.x0,
            t.y0,
            t.en(),
            t.boy(),
            null_mut(),
            null_mut(),
            ornek,
            null(),
        );
        if h.is_null() {
            return false;
        }
        let kapali: i32 = 1;
        DwmSetWindowAttribute(h, DWMWA_TRANSITIONS_FORCEDISABLED as u32, (&raw const kapali).cast(), 4);
        let a = c.ayar();
        let mut f = POINT { x: 0, y: 0 };
        GetCursorPos(&mut f);
        let mut s = Secici {
            c: c.clone(),
            h,
            bas_nokta: (t.x0, t.y0),
            resim,
            tuval,
            ekran: 0,
            yazi: Yazilar::yeni(1.0),
            ekranlar,
            mod_: m,
            birim: a.birim,
            bicim: a.bicim,
            oto_kenar: a.oto_kenar,
            buyutec: a.buyutec,
            hosgoru: a.hosgoru,
            fare: (0, 0),
            bas: None,
            basili: false,
            shift: false,
            son: None,
            kopyalandi: false,
            kapaniyor: false,
            altta: false,
            cubuk: Alan::default(),
            dugmeler: Vec::new(),
            tam: true,
            pencereden,
        };
        s.ekran = usize::MAX;
        s.fareyi_koy((f.x - t.x0, f.y - t.y0));
        // Gizli pencereye çizilen kaybolur; ilk tam çizim gösterildikten sonra yapılır.
        ShowWindow(h, SW_SHOW);
        s.ciz();
        ACIK_OLAN.with(|x| *x.borrow_mut() = Some(s));
        SetForegroundWindow(h);
        SetFocus(h);
    }
    true
}

fn kapat() {
    // Durum önce dışarı alınır: pencere silinirken gelen iletiler ona dokunmaz.
    let Some(s) = ACIK_OLAN.with(|s| s.try_borrow_mut().ok().and_then(|mut s| s.take())) else { return };
    if s.pencereden {
        // Öndeyken çağrılır; sonra Windows izin vermeyebilir.
        s.c.one_getir();
    }
    unsafe {
        DestroyWindow(s.h);
    }
}

fn kesisir(a: Alan, b: Alan) -> bool {
    a.x0 < b.x1 && b.x0 < a.x1 && a.y0 < b.y1 && b.y0 < a.y1
}

impl Secici {
    fn olcek(&self) -> f32 {
        self.ekranlar[self.ekran].olcek
    }

    fn p(&self, x: f32) -> i32 {
        (x * self.olcek()).round() as i32
    }

    fn yenile(&self) {
        unsafe {
            InvalidateRect(self.h, null(), 0);
        }
    }

    fn mod_sec(&mut self, m: Mod) {
        if self.kapaniyor {
            return;
        }
        self.mod_ = m;
        self.bas = None;
        self.basili = false;
        self.son = None;
        self.kopyalandi = false;
        self.yenile();
    }

    fn fareyi_koy(&mut self, f: (i32, i32)) {
        let f = (f.0.clamp(0, self.tuval.en - 1), f.1.clamp(0, self.tuval.boy - 1));
        self.fare = f;
        let yeni = self.ekranlar.iter().position(|m| m.alan.icinde(f)).unwrap_or(self.ekran.min(self.ekranlar.len() - 1));
        if yeni != self.ekran {
            self.ekran = yeni;
            self.yazi = Yazilar::yeni(self.olcek());
            self.cubugu_diz();
        }
    }

    fn renk(&self) -> u32 {
        self.resim.dilim()[(self.fare.1 * self.resim.en + self.fare.0) as usize]
    }

    fn sekil(&self) -> Sekil {
        if self.mod_ == Mod::Cizgi { Sekil::Cizgi } else { Sekil::Kutu }
    }

    /// Sürüklenen şeklin öteki ucu.
    fn uc(&self, bas: (i32, i32)) -> (i32, i32) {
        if self.shift { hizala(self.sekil(), bas, self.fare) } else { self.fare }
    }

    /// Ekranda gösterilecek şekil: süren, biten ya da imlecin altında bulunan.
    fn simdiki(&self) -> Option<Son> {
        if self.mod_ == Mod::Renk {
            return None;
        }
        if let Some(b) = self.bas {
            let u = self.uc(b);
            let oynadi = !self.basili || (u.0 - b.0).abs() > 3 || (u.1 - b.1).abs() > 3;
            if oynadi || !self.oto_kenar || self.mod_ == Mod::Cizgi {
                return Some(if self.mod_ == Mod::Cizgi { Son::Cizgi(b, u) } else { Son::Kutu(Alan::koseler(b, u)) });
            }
        }
        if self.son.is_some() {
            return self.son;
        }
        (self.mod_ == Mod::Alan && self.oto_kenar && !self.cubuk.icinde(self.fare)).then(|| Son::Kutu(self.bul()))
    }

    fn bul(&self) -> Alan {
        kenar_bul(self.resim.dilim(), self.resim.en, self.ekranlar[self.ekran].alan, self.fare, self.hosgoru)
    }

    fn olcu(&self, s: Son) -> Olcu {
        let mm = self.ekranlar[self.ekran].px_mm;
        match s {
            Son::Kutu(a) => Olcu::kutu(a.en(), a.boy(), mm),
            Son::Cizgi(a, b) => Olcu::cizgi(b.0 - a.0, b.1 - a.1, mm),
        }
    }

    fn bitir(&mut self, s: Son) {
        self.bas = None;
        self.son = Some(s);
        self.kopyalandi = self.c.olcu_ekle(self.olcu(s));
        self.yenile();
    }

    fn renk_al(&mut self) {
        self.kopyalandi = self.c.renk_ekle(self.renk());
        if !self.shift {
            // Kısa bir an "kopyalandı" yazısı görünsün, sonra kapansın.
            self.kapaniyor = true;
            unsafe {
                SetTimer(self.h, SAYAC_KAPAN, 700, None);
            }
        }
        self.yenile();
    }

    /// Doğru dönerse seçici kapanır.
    fn dugmeye(&mut self, d: Dugme) -> bool {
        match d {
            Dugme::Mod(m) => self.mod_sec(m),
            Dugme::Birim => self.birim_degis(),
            Dugme::Kapat => return true,
        }
        false
    }

    fn birim_degis(&mut self) {
        if self.mod_ == Mod::Renk {
            let i = Bicim::HEPSI.iter().position(|b| *b == self.bicim).unwrap_or(0);
            self.bicim = Bicim::HEPSI[(i + 1) % 4];
            let b = self.bicim;
            self.c.ayar_degis(|a| a.bicim = b);
        } else {
            self.birim = self.birim.sonraki();
            let b = self.birim;
            self.c.ayar_degis(|a| a.birim = b);
        }
        self.kopyalandi = false;
        self.cubugu_diz();
        self.yenile();
    }

    fn basildi(&mut self) -> bool {
        if self.kapaniyor {
            return false;
        }
        if self.bas.is_none() {
            if let Some(d) = self.dugmeler.iter().find(|d| d.0.icinde(self.fare)).map(|d| d.1) {
                return self.dugmeye(d);
            }
            if self.cubuk.icinde(self.fare) {
                return false;
            }
        }
        if self.mod_ == Mod::Renk {
            self.renk_al();
            return false;
        }
        self.basili = true;
        self.kopyalandi = false;
        if self.bas.is_none() {
            self.son = None;
            self.bas = Some(self.fare);
        } else {
            // İki tıkla ölçmenin ikinci tıkı.
            self.basili = false;
            let s = self.simdiki();
            if let Some(s) = s {
                self.bitir(s);
            }
        }
        self.yenile();
        false
    }

    fn birakildi(&mut self) {
        if !self.basili {
            return;
        }
        self.basili = false;
        let Some(b) = self.bas else { return };
        let oynadi = (self.fare.0 - b.0).abs() > 3 || (self.fare.1 - b.1).abs() > 3;
        if oynadi {
            if let Some(s) = self.simdiki() {
                self.bitir(s);
            }
        } else if self.mod_ == Mod::Alan && self.oto_kenar {
            self.bas = None;
            let a = self.bul();
            self.bitir(Son::Kutu(a));
        }
        // Kıpırdamadan bırakılan çizgi: ikinci tık beklenir.
        self.yenile();
    }

    /// Doğru dönerse seçici kapanır.
    fn tus(&mut self, t: u16) -> bool {
        let adim = if self.shift { 10 } else { 1 };
        match t {
            VK_ESCAPE => return true,
            VK_SHIFT => self.yenile(),
            0x31 | VK_NUMPAD1 => self.mod_sec(Mod::Alan),
            0x32 | VK_NUMPAD2 => self.mod_sec(Mod::Cizgi),
            0x33 | VK_NUMPAD3 => self.mod_sec(Mod::Renk),
            0x42 => self.birim_degis(),
            VK_TAB => {
                self.altta = !self.altta;
                self.cubugu_diz();
                self.yenile();
            }
            VK_RETURN => {
                let kapan = self.basildi();
                // Tuşla ölçerken "bırakma" yoktur: ilk basış başlatır, ikincisi bitirir.
                if self.mod_ == Mod::Alan && self.oto_kenar && self.basili {
                    self.birakildi();
                }
                self.basili = false;
                return kapan;
            }
            VK_LEFT | VK_RIGHT | VK_UP | VK_DOWN => {
                let (dx, dy) = match t {
                    VK_LEFT => (-adim, 0),
                    VK_RIGHT => (adim, 0),
                    VK_UP => (0, -adim),
                    _ => (0, adim),
                };
                self.fareyi_koy((self.fare.0 + dx, self.fare.1 + dy));
                unsafe {
                    SetCursorPos(self.fare.0 + self.bas_nokta.0, self.fare.1 + self.bas_nokta.1);
                }
                self.yenile();
            }
            _ => {}
        }
        false
    }

    fn teker(&mut self, yukari: bool) {
        if self.mod_ != Mod::Alan || !self.oto_kenar {
            return;
        }
        self.hosgoru = if yukari { self.hosgoru + 4 } else { self.hosgoru.saturating_sub(4) }.clamp(4, 120);
        self.son = None;
        self.yenile();
    }

    // ---- Çizim ----

    fn dugme_yazilari(&self) -> [(Dugme, &'static str, &'static str); 5] {
        let b = if self.mod_ == Mod::Renk { self.bicim.ad() } else { self.birim.ad() };
        [
            (Dugme::Mod(Mod::Alan), "1", iki("Alan", "Area")),
            (Dugme::Mod(Mod::Cizgi), "2", iki("Çizgi", "Line")),
            (Dugme::Mod(Mod::Renk), "3", iki("Renk", "Color")),
            (Dugme::Birim, "B", b),
            (Dugme::Kapat, "Esc", iki("Kapat", "Close")),
        ]
    }

    fn ipucu(&self) -> String {
        match self.mod_ {
            Mod::Alan if self.oto_kenar => ikif!(
                "Tıkla: bulunan parça  ·  Sürükle: kendi alanın  ·  Shift: kare  ·  Tekerlek: hassasiyet {}",
                "Click: found shape  ·  Drag: your own area  ·  Shift: square  ·  Wheel: tolerance {}",
                self.hosgoru
            ),
            Mod::Alan => iki("Sürükle ya da iki köşeye tıkla  ·  Shift: kare  ·  Ok tuşları: 1 piksel", "Drag or click two corners  ·  Shift: square  ·  Arrow keys: 1 pixel").into(),
            Mod::Cizgi => iki("Sürükle ya da iki uca tıkla  ·  Shift: düz çizgi  ·  Ok tuşları: 1 piksel", "Drag or click both ends  ·  Shift: straight  ·  Arrow keys: 1 pixel").into(),
            Mod::Renk => iki("Tıkla: kodu kopyala  ·  Shift + tıkla: seçmeye devam  ·  Ok tuşları: 1 piksel", "Click: copy the code  ·  Shift + click: keep picking  ·  Arrow keys: 1 pixel").into(),
        }
    }

    /// Üst çubuğun ve düğmelerinin yerini hesaplar.
    fn cubugu_diz(&mut self) {
        let e = self.ekranlar[self.ekran].alan;
        let (ic, ara, boy) = (self.p(12.0), self.p(6.0), self.p(34.0));
        let mut enler = Vec::new();
        for (d, k, ad) in self.dugme_yazilari() {
            let en = self.tuval.yazi_boyu(self.yazi.kucuk, k).0 + self.tuval.yazi_boyu(self.yazi.orta, ad).0;
            // Birim adı değişince düğmeler yerinden oynamasın.
            let en = if d == Dugme::Birim { en.max(self.p(48.0)) } else { en };
            enler.push((d, en + self.p(30.0)));
        }
        let satir: i32 = enler.iter().map(|e| e.1).sum::<i32>() + ara * 4;
        let ipucu_en = self.tuval.yazi_boyu(self.yazi.kucuk, &self.ipucu()).0;
        let en = satir.max(ipucu_en) + ic * 2;
        let yuk = ic + boy + self.p(6.0) + self.p(18.0) + self.p(9.0);
        let x = e.x0 + (e.en() - en) / 2;
        let y = if self.altta { e.y1 - yuk - self.p(16.0) } else { e.y0 + self.p(16.0) };
        self.cubuk = Alan::yeni(x, y, x + en, y + yuk);
        let mut dx = x + (en - satir) / 2;
        self.dugmeler.clear();
        for (d, w) in enler {
            self.dugmeler.push((Alan::yeni(dx, y + ic, dx + w, y + ic + boy), d));
            dx += w + ara;
        }
    }

    fn cubugu_ciz(&mut self) {
        self.cubugu_diz();
        let (c, r) = (self.cubuk, 14.0 * self.olcek());
        self.tuval.kutu(c, r, cizim::zemin(), 0.96, Some(cizim::kenar()));
        let yazilar = self.dugme_yazilari();
        for (i, (a, d)) in self.dugmeler.clone().into_iter().enumerate() {
            let secili = d == Dugme::Mod(self.mod_);
            let ustunde = a.icinde(self.fare);
            let zemin = if secili { cizim::bakir() } else if ustunde { cizim::uzeri() } else { cizim::dugme() };
            self.tuval.kutu(a, 9.0 * self.olcek(), zemin, 1.0, (!secili).then_some(cizim::kenar()));
            let (_, k, ad) = yazilar[i];
            let (ke, kb) = self.tuval.yazi_boyu(self.yazi.kucuk, k);
            let (ae, ab) = self.tuval.yazi_boyu(self.yazi.orta, ad);
            let ara = self.p(7.0);
            let x = a.x0 + (a.en() - ke - ae - ara) / 2;
            let y = (a.y0 + a.y1) / 2;
            self.tuval.yaz(self.yazi.kucuk, x, y - kb / 2, k, if secili { cizim::parlama() } else { cizim::sonuk() });
            self.tuval.yaz(self.yazi.orta, x + ke + ara, y - ab / 2, ad, if secili { cizim::ustu() } else { cizim::yazi() });
        }
        let y = c.y1 - self.p(18.0);
        self.tuval.yaz_orta(self.yazi.kucuk, (c.x0 + c.x1) / 2, y, &self.ipucu(), cizim::sonuk());
    }

    /// Kutuyu ekranın içinde tutar.
    fn sigdir(&self, x: i32, y: i32, en: i32, boy: i32) -> Alan {
        let e = self.ekranlar[self.ekran].alan;
        let k = self.p(8.0);
        let x = x.clamp(e.x0 + k, (e.x1 - en - k).max(e.x0 + k));
        let y = y.clamp(e.y0 + k, (e.y1 - boy - k).max(e.y0 + k));
        Alan::yeni(x, y, x + en, y + boy)
    }

    /// Şekle bağlı büyük ölçü yazısı.
    fn etiket(&mut self, s: Son) -> Alan {
        let m = self.olcu(s).metin(self.birim);
        let (ye, yb) = self.tuval.yazi_boyu(self.yazi.buyuk, &m);
        let (en, boy) = (ye + self.p(24.0), yb + self.p(8.0));
        let e = self.ekranlar[self.ekran].alan;
        let k = self.p(10.0);
        let a = match s {
            Son::Kutu(a) => a,
            Son::Cizgi(a, b) => Alan::koseler(a, b),
        };
        let x = (a.x0 + a.x1) / 2 - en / 2;
        // Altına, sığmazsa üstüne, o da olmazsa içine.
        let y = if a.y1 + k + boy < e.y1 {
            a.y1 + k
        } else if a.y0 - k - boy > e.y0 {
            a.y0 - k - boy
        } else {
            a.y1 - k - boy
        };
        let mut q = self.sigdir(x, y, en, boy);
        if kesisir(q, self.cubuk) {
            let y = if self.altta { self.cubuk.y0 - boy - k } else { self.cubuk.y1 + k };
            q = self.sigdir(q.x0, y, en, boy);
        }
        self.tuval.kutu(q, 10.0 * self.olcek(), cizim::zemin(), 0.96, Some(cizim::bakir()));
        self.tuval.yaz_orta(self.yazi.buyuk, (q.x0 + q.x1) / 2, (q.y0 + q.y1) / 2, &m, cizim::parlama());
        q
    }

    /// İmlecin yanındaki kutu: büyüteç ve ayrıntı.
    fn yan_kutu(&mut self, simdiki: Option<Son>, etiket: Option<Alan>) {
        let renkli = self.mod_ == Mod::Renk;
        let renk = self.renk();
        // (yazı, büyük mü, renk)
        let mut satirlar: Vec<(String, bool, u32)> = Vec::new();
        if renkli {
            satirlar.push((self.bicim.yaz(renk), true, cizim::yazi()));
            satirlar.push((renk_adi(renk).into(), false, cizim::sonuk()));
            if self.bicim != Bicim::Hex {
                satirlar.push((Bicim::Hex.yaz(renk), false, cizim::sonuk()));
            }
        } else {
            let (x, y) = (self.fare.0 + self.bas_nokta.0, self.fare.1 + self.bas_nokta.1);
            satirlar.push((format!("x {x}   y {y}"), false, cizim::yazi()));
            if let Some(s) = simdiki {
                for p in self.olcu(s).alt(self.birim).split("  ·  ") {
                    satirlar.push((p.into(), false, cizim::sonuk()));
                }
            }
        }
        if self.kopyalandi {
            satirlar.push((iki("Kopyalandı", "Copied").into(), true, cizim::acik()));
        }
        let buyutec = self.buyutec || renkli;
        let hucre = self.p(8.0).max(4);
        let (sx, sy) = (17, 11);
        let ic = self.p(10.0);
        let (be, bb) = if buyutec { (hucre * sx, hucre * sy) } else { (0, 0) };
        let mut en = be;
        let mut boy = bb + if buyutec { self.p(8.0) } else { 0 };
        for (m, b, _) in &satirlar {
            let (e, y) = self.tuval.yazi_boyu(if *b { self.yazi.orta } else { self.yazi.kucuk }, m);
            en = en.max(e);
            boy += y;
        }
        if renkli {
            en = en.max(self.p(168.0));
        }
        let (en, boy) = (en + ic * 2, boy + ic * 2);
        // Dört köşeden, ölçü yazısına ve çubuğa değmeyen ilk yer.
        let u = self.p(26.0);
        let e = self.ekranlar[self.ekran].alan;
        let (fx, fy) = self.fare;
        let cubuk = self.cubuk;
        let mut yerler = vec![(fx + u, fy + u), (fx - u - en, fy + u), (fx + u, fy - u - boy), (fx - u - en, fy - u - boy)];
        // Ölçü yazısı yolu kapatıyorsa altına, üstüne ya da yanına geçer.
        if let Some(t) = etiket {
            let b = self.p(8.0);
            yerler.extend([(fx + u, t.y1 + b), (fx - u - en, t.y1 + b), (fx + u, t.y0 - b - boy), (fx - u - en, t.y0 - b - boy)]);
            yerler.extend([(t.x1 + b, fy + u), (t.x0 - b - en, fy + u), (t.x1 + b, fy - u - boy), (t.x0 - b - en, fy - u - boy)]);
        }
        let uygun = |a: &Alan| {
            a.x0 >= e.x0 && a.y0 >= e.y0 && a.x1 <= e.x1 && a.y1 <= e.y1 && !etiket.is_some_and(|t| kesisir(*a, t)) && (self.bas.is_some() || !kesisir(*a, cubuk))
        };
        let aday: Vec<Alan> = yerler.iter().map(|y| Alan::yeni(y.0, y.1, y.0 + en, y.1 + boy)).collect();
        let icinde = |a: &&Alan| a.x0 >= e.x0 && a.y0 >= e.y0 && a.x1 <= e.x1 && a.y1 <= e.y1;
        let q = aday
            .iter()
            .find(|a| uygun(a))
            .or_else(|| aday.iter().find(icinde))
            .copied()
            .unwrap_or_else(|| self.sigdir(fx + u, fy + u, en, boy));
        self.tuval.kutu(q, 12.0 * self.olcek(), cizim::zemin(), 0.96, Some(cizim::kenar()));
        let mut y = q.y0 + ic;
        if buyutec {
            let bx = q.x0 + (en - be) / 2;
            self.buyutec_ciz(bx, y, hucre, sx, sy);
            y += bb + self.p(8.0);
        }
        if renkli {
            // Rengin kendisi, yazının sağında dolu kutu olarak.
            let k = self.p(34.0);
            self.tuval.kutu(Alan::yeni(q.x1 - ic - k, y, q.x1 - ic, y + k), 8.0 * self.olcek(), renk, 1.0, Some(cizim::sonuk()));
        }
        for (m, b, r) in satirlar {
            let f = if b { self.yazi.orta } else { self.yazi.kucuk };
            self.tuval.yaz(f, q.x0 + ic, y, &m, r);
            y += self.tuval.yazi_boyu(f, &m).1;
        }
    }

    fn buyutec_ciz(&mut self, bx: i32, by: i32, h: i32, sx: i32, sy: i32) {
        let e = self.ekranlar[self.ekran].alan;
        for j in 0..sy {
            for i in 0..sx {
                let p = (self.fare.0 + i - sx / 2, self.fare.1 + j - sy / 2);
                let renk = if e.icinde(p) { self.resim.dilim()[(p.1 * self.resim.en + p.0) as usize] } else { cizim::zemin() };
                // Hücreler arası ince çizgi, pikselleri saymayı kolaylaştırır.
                let a = Alan::yeni(bx + i * h, by + j * h, bx + (i + 1) * h, by + (j + 1) * h);
                self.tuval.hucre(a, renk, karistir(renk, if parlak(renk) { 0 } else { 0xFFFFFF }, 0.13));
            }
        }
        let (cx, cy) = (bx + sx / 2 * h, by + sy / 2 * h);
        let o = Alan::yeni(cx, cy, cx + h, cy + h);
        self.tuval.cerceve(o, 2, cizim::acik());
        self.tuval.cerceve(Alan::yeni(o.x0 - 2, o.y0 - 2, o.x1 + 2, o.y1 + 2), 1, cizim::dis());
    }

    fn ciz(&mut self) {
        let eski = std::mem::take(&mut self.tuval.kirli);
        for a in &eski {
            self.tuval.tazele(&self.resim, *a);
        }
        let e = self.ekranlar[self.ekran].alan;
        let cubukta = self.cubuk.icinde(self.fare) && self.bas.is_none();
        let simdiki = self.simdiki();
        let k = self.p(2.0).max(2);
        // İmleçten geçen ince kılavuz çizgileri: elle çizerken hizayı gösterir.
        if !cubukta && self.mod_ != Mod::Renk && (self.bas.is_some() || !self.oto_kenar || self.mod_ == Mod::Cizgi) {
            let (x, y) = self.fare;
            self.tuval.dolgu(Alan::yeni(e.x0, y, e.x1, y + 1), cizim::acik(), 0.45);
            self.tuval.dolgu(Alan::yeni(x, e.y0, x + 1, e.y1), cizim::acik(), 0.45);
        }
        match simdiki {
            Some(Son::Kutu(a)) => {
                // Ekranın kenarına dayanan şeklin çizgisi görünsün diye içeri alınır.
                let c = Alan::yeni(a.x0.max(e.x0 + k), a.y0.max(e.y0 + k), a.x1.min(e.x1 - k), a.y1.min(e.y1 - k));
                self.tuval.cerceve(c, k, if self.son.is_some() || self.bas.is_some() { cizim::acik() } else { cizim::bakir() });
                self.tuval.cerceve(Alan::yeni(c.x0 - k, c.y0 - k, c.x1 + k, c.y1 + k), 1, cizim::dis());
            }
            Some(Son::Cizgi(a, b)) => {
                let o = self.olcek();
                self.tuval.cizgi(a, b, 4.0 * o, cizim::dis());
                self.tuval.cizgi(a, b, 2.0 * o, cizim::acik());
                for u in [a, b] {
                    let r = self.p(4.0);
                    self.tuval.kutu(Alan::yeni(u.0 - r, u.1 - r, u.0 + r + 1, u.1 + r + 1), r as f32 + 0.5, cizim::acik(), 1.0, Some(cizim::dis()));
                }
            }
            None => {}
        }
        if self.bas.is_none() {
            self.cubugu_ciz();
        }
        let etiket = simdiki.filter(|_| !cubukta || self.son.is_some()).map(|s| self.etiket(s));
        if !cubukta {
            self.yan_kutu(simdiki, etiket);
        }
        if std::mem::take(&mut self.tam) {
            self.tuval.goster(self.h, &[self.tuval.tam()]);
        } else {
            self.tuval.goster(self.h, &eski);
            self.tuval.goster(self.h, &self.tuval.kirli);
        }
    }
}

fn parlak(c: u32) -> bool {
    ((c >> 16) & 255) * 3 + ((c >> 8) & 255) * 6 + (c & 255) > 1280
}

fn ile<R>(f: impl FnOnce(&mut Secici) -> R) -> Option<R> {
    ACIK_OLAN.with(|s| s.try_borrow_mut().ok().and_then(|mut s| s.as_mut().map(f)))
}

unsafe extern "system" fn islem(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    let nokta = || ((l & 0xFFFF) as i16 as i32, ((l >> 16) & 0xFFFF) as i16 as i32);
    let shift = GetKeyState(VK_SHIFT as i32) < 0;
    match m {
        WM_ERASEBKGND => return 1,
        WM_PAINT => {
            ValidateRect(h, null());
            ile(|s| {
                s.shift = shift;
                s.ciz()
            });
            return 0;
        }
        WM_SETCURSOR => {
            let el = ile(|s| s.bas.is_none() && s.dugmeler.iter().any(|d| d.0.icinde(s.fare))).unwrap_or(false);
            SetCursor(LoadCursorW(null_mut(), if el { IDC_HAND } else { IDC_CROSS }));
            return 1;
        }
        WM_MOUSEMOVE => {
            ile(|s| {
                if !s.kapaniyor && s.fare != nokta() {
                    s.fareyi_koy(nokta());
                    if s.mod_ == Mod::Renk {
                        s.kopyalandi = false;
                    }
                    s.yenile();
                }
            });
            return 0;
        }
        WM_LBUTTONDOWN => {
            let kapan = ile(|s| {
                s.shift = shift;
                s.fareyi_koy(nokta());
                s.basildi()
            });
            if kapan == Some(true) {
                kapat();
            } else {
                SetCapture(h);
            }
            return 0;
        }
        WM_LBUTTONUP => {
            ReleaseCapture();
            ile(|s| {
                s.shift = shift;
                s.fareyi_koy(nokta());
                s.birakildi()
            });
            return 0;
        }
        WM_RBUTTONUP => {
            kapat();
            return 0;
        }
        WM_MOUSEWHEEL => {
            ile(|s| s.teker((w >> 16) as i16 > 0));
            return 0;
        }
        WM_KEYDOWN => {
            let kapan = ile(|s| {
                s.shift = shift;
                s.tus(w as u16)
            });
            if kapan == Some(true) {
                kapat();
            }
            return 0;
        }
        WM_KEYUP if w as u16 == VK_SHIFT => {
            ile(|s| s.yenile());
            return 0;
        }
        WM_TIMER if w == SAYAC_KAPAN => {
            KillTimer(h, SAYAC_KAPAN);
            kapat();
            return 0;
        }
        // Başka pencereye geçilirse ya da ekran düzeni değişirse donmuş görüntü ortada kalmaz.
        WM_ACTIVATE if w & 0xFFFF == 0 => {
            kapat();
            return 0;
        }
        WM_DISPLAYCHANGE | WM_CLOSE => {
            kapat();
            return 0;
        }
        _ => {}
    }
    DefWindowProcW(h, m, w, l)
}
