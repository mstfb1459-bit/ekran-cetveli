//! Programın beyni: ayarlar, ölçü ve renk geçmişi, kısayollar.
//! Pencere, saat yanındaki simge ve ekran üstü araçlar aynı yerden okur; hepsi hep aynıdır.

use crate::{
    cetvel,
    monitor::Monitor,
    olcum::{Bicim, Birim, Olcu},
    secici::{self, Mod},
};
use corseus_ortak::{
    dil::{self, iki},
    egui, ikif,
    tepsi::Tepsi,
    win,
};
use std::{
    collections::HashMap,
    path::{Path, PathBuf},
    ptr::null_mut,
    sync::{
        atomic::{AtomicBool, AtomicU32, Ordering},
        mpsc::Sender,
        Arc, Mutex, MutexGuard, OnceLock,
    },
};
use windows_sys::Win32::Foundation::GlobalFree;
use windows_sys::Win32::System::DataExchange::{CloseClipboard, EmptyClipboard, OpenClipboard, SetClipboardData};
use windows_sys::Win32::System::Memory::{GlobalAlloc, GlobalLock, GlobalUnlock, GMEM_MOVEABLE};
use windows_sys::Win32::System::Threading::GetCurrentThreadId;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{RegisterHotKey, UnregisterHotKey, MOD_CONTROL, MOD_NOREPEAT, MOD_WIN};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    DispatchMessageW, GetMessageW, PeekMessageW, PostThreadMessageW, TranslateMessage, MSG, PM_NOREMOVE, WM_APP, WM_HOTKEY,
};

pub const AD: &str = "EkranCetveli";
const WM_KISAYOL: u32 = WM_APP + 10;
const WM_KOMUT: u32 = WM_APP + 11;
/// Geçmişte en çok bu kadar kayıt durur.
const EN_COK: usize = 200;

pub fn gorunen_ad() -> &'static str {
    iki("Ekran Cetveli", "Screen Ruler")
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Komut {
    Alan,
    Cizgi,
    Renk,
    /// Cetveli gösterir ya da gizler.
    Cetvel,
}

impl Komut {
    pub const HEPSI: [Komut; 4] = [Komut::Alan, Komut::Cizgi, Komut::Renk, Komut::Cetvel];

    pub fn ad(self) -> &'static str {
        match self {
            Komut::Alan => iki("Alan ölç", "Measure an area"),
            Komut::Cizgi => iki("Çizgi ölç", "Measure a line"),
            Komut::Renk => iki("Renk al", "Pick a color"),
            Komut::Cetvel => iki("Cetvel", "Ruler"),
        }
    }

    pub fn tus(self) -> &'static str {
        match self {
            Komut::Alan => "Ctrl + Win + A",
            Komut::Cizgi => "Ctrl + Win + W",
            Komut::Renk => "Ctrl + Win + R",
            Komut::Cetvel => "Ctrl + Win + Y",
        }
    }

    fn harf(self) -> u32 {
        self.tus().as_bytes()[self.tus().len() - 1] as u32
    }

    fn no(self) -> i32 {
        self as i32 + 1
    }

    fn coz(n: i32) -> Option<Komut> {
        Self::HEPSI.into_iter().find(|k| k.no() == n)
    }
}

#[derive(Clone, PartialEq, Debug)]
pub struct Ayar {
    /// 0: Windows diline uy, 1: Türkçe, 2: English.
    pub dil: u8,
    pub birim: Birim,
    pub bicim: Bicim,
    /// Ölçü alınınca panoya da koyar.
    pub oto_kopya: bool,
    /// Alan ölçerken imlecin altındaki parçanın kenarını bulur.
    pub oto_kenar: bool,
    /// Renk bu kadar değişince kenar sayılır.
    pub hosgoru: u32,
    pub buyutec: bool,
    pub kisayol: bool,
    pub tepsi: bool,
    pub az_hareket: bool,
}

impl Default for Ayar {
    fn default() -> Self {
        Ayar {
            dil: 0,
            birim: Birim::Px,
            bicim: Bicim::Hex,
            oto_kopya: true,
            oto_kenar: true,
            hosgoru: 16,
            buyutec: true,
            kisayol: true,
            tepsi: true,
            az_hareket: false,
        }
    }
}

impl Ayar {
    fn dili_uygula(&self) {
        dil::sec(match self.dil {
            1 => false,
            2 => true,
            _ => dil::windows_ingilizce(),
        });
    }
}

/// Yapışan cetvelin son yeri.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct CetvelYeri {
    pub x: i32,
    pub y: i32,
    pub uz: i32,
    pub dik: bool,
}

/// `ayar.txt` içindeki her şey.
#[derive(Clone, PartialEq, Debug, Default)]
struct Kayit {
    ayar: Ayar,
    cetvel: Option<CetvelYeri>,
    /// Ekran adı -> elle ayarlanan gerçek en (milimetre).
    ekran_mm: HashMap<String, f32>,
    anlatildi: bool,
}

impl Kayit {
    fn oku(m: &str) -> Kayit {
        let mut k = Kayit::default();
        for s in m.lines() {
            let Some((ad, v)) = s.split_once('=') else { continue };
            let (ad, v) = (ad.trim(), v.trim());
            let b = v == "1";
            let n = || v.parse::<u32>().unwrap_or(0);
            let a = &mut k.ayar;
            match ad {
                "dil" => a.dil = n().min(2) as u8,
                "birim" => a.birim = Birim::coz(n().min(2) as u8),
                "bicim" => a.bicim = Bicim::coz(n().min(3) as u8),
                "oto_kopya" => a.oto_kopya = b,
                "oto_kenar" => a.oto_kenar = b,
                "hosgoru" => a.hosgoru = n().clamp(2, 120),
                "buyutec" => a.buyutec = b,
                "kisayol" => a.kisayol = b,
                "tepsi" => a.tepsi = b,
                "az_hareket" => a.az_hareket = b,
                "tepsi_anlatildi" => k.anlatildi = b,
                "cetvel" => {
                    let p: Vec<i32> = v.split_whitespace().filter_map(|x| x.parse().ok()).collect();
                    if let [x, y, uz, dik] = p[..] {
                        k.cetvel = Some(CetvelYeri { x, y, uz: uz.clamp(50, 100_000), dik: dik == 1 });
                    }
                }
                _ => {
                    if let (Some(e), Ok(mm)) = (ad.strip_prefix("ekran."), v.parse::<f32>()) {
                        if mm.is_finite() && (30.0..20_000.0).contains(&mm) {
                            k.ekran_mm.insert(e.into(), mm);
                        }
                    }
                }
            }
        }
        k
    }

    fn yaz(&self) -> String {
        let a = &self.ayar;
        let b = |x: bool| x as u8;
        let mut m = format!(
            "dil={}\nbirim={}\nbicim={}\noto_kopya={}\noto_kenar={}\nhosgoru={}\nbuyutec={}\nkisayol={}\ntepsi={}\naz_hareket={}\ntepsi_anlatildi={}\n",
            a.dil,
            a.birim.no(),
            a.bicim as u8,
            b(a.oto_kopya),
            b(a.oto_kenar),
            a.hosgoru,
            b(a.buyutec),
            b(a.kisayol),
            b(a.tepsi),
            b(a.az_hareket),
            b(self.anlatildi),
        );
        if let Some(c) = self.cetvel {
            m += &format!("cetvel={} {} {} {}\n", c.x, c.y, c.uz, b(c.dik));
        }
        let mut e: Vec<_> = self.ekran_mm.iter().collect();
        e.sort_by(|x, y| x.0.cmp(y.0));
        for (ad, mm) in e {
            m += &format!("ekran.{ad}={mm:.2}\n");
        }
        m
    }
}

pub struct Pencerem {
    pub ctx: egui::Context,
    pub tutamac: isize,
}

pub struct Cekirdek {
    kayit: Mutex<Kayit>,
    olculer: Mutex<Vec<Olcu>>,
    renkler: Mutex<Vec<u32>>,
    mesajlar: Mutex<Vec<String>>,
    pub pencere: Mutex<Option<Pencerem>>,
    pub ac: Mutex<Option<Sender<()>>>,
    pub tepsi: OnceLock<Tepsi>,
    pub cikis: AtomicBool,
    pub cetvel_acik: AtomicBool,
    arac_is: AtomicU32,
    /// Başka programın tuttuğu için alınamayan kısayollar.
    alinamayan: Mutex<Vec<Komut>>,
}

fn kilit<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

fn dosya(ad: &str) -> PathBuf {
    win::veri_klasoru(AD).join(ad)
}

/// Önce yanına yazar, sonra yerine koyar: elektrik gitse de eski dosya sağlam kalır.
fn guvenli_yaz(d: &Path, m: &str) -> std::io::Result<()> {
    if let Some(k) = d.parent() {
        std::fs::create_dir_all(k)?;
    }
    let g = d.with_extension("yeni");
    {
        use std::io::Write;
        let mut f = std::fs::File::create(&g)?;
        f.write_all(m.as_bytes())?;
        f.sync_all()?;
    }
    std::fs::rename(&g, d)
}

fn olculeri_oku(m: &str) -> Vec<Olcu> {
    m.lines().filter_map(Olcu::oku).take(EN_COK).collect()
}

fn renkleri_oku(m: &str) -> Vec<u32> {
    m.lines().filter_map(renk_coz).take(EN_COK).collect()
}

/// "#FF8800", "ff8800" ya da "#F80" yazısını renge çevirir.
pub fn renk_coz(s: &str) -> Option<u32> {
    let s = s.trim().trim_start_matches('#');
    if !s.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    match s.len() {
        6 => u32::from_str_radix(s, 16).ok(),
        3 => u32::from_str_radix(&s.chars().flat_map(|c| [c, c]).collect::<String>(), 16).ok(),
        _ => None,
    }
}

/// Yazıyı panoya koyar. Pano o an başka programdaysa birkaç kez dener.
pub fn panoya(s: &str) -> bool {
    let w = win::genis(s);
    unsafe {
        let mut acildi = false;
        for i in 0..8 {
            if OpenClipboard(null_mut()) != 0 {
                acildi = true;
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(5 + i * 5));
        }
        if !acildi {
            return false;
        }
        EmptyClipboard();
        let g = GlobalAlloc(GMEM_MOVEABLE, w.len() * 2);
        let mut ok = false;
        if !g.is_null() {
            let p = GlobalLock(g);
            if !p.is_null() {
                std::ptr::copy_nonoverlapping(w.as_ptr(), p.cast(), w.len());
                GlobalUnlock(g);
                // 13: CF_UNICODETEXT. Başarılıysa bellek artık Windows'undur.
                ok = !SetClipboardData(13, g).is_null();
            }
            if !ok {
                GlobalFree(g);
            }
        }
        CloseClipboard();
        ok
    }
}

impl Cekirdek {
    pub fn baslat() -> Arc<Cekirdek> {
        let oku = |ad: &str| std::fs::read(dosya(ad)).map(|b| String::from_utf8_lossy(&b).into_owned()).unwrap_or_default();
        let kayit = Kayit::oku(&oku("ayar.txt"));
        kayit.ayar.dili_uygula();
        let c = Arc::new(Cekirdek {
            kayit: Mutex::new(kayit),
            olculer: Mutex::new(olculeri_oku(&oku("olculer.txt"))),
            renkler: Mutex::new(renkleri_oku(&oku("renkler.txt"))),
            mesajlar: Default::default(),
            pencere: Default::default(),
            ac: Default::default(),
            tepsi: OnceLock::new(),
            cikis: AtomicBool::new(false),
            cetvel_acik: AtomicBool::new(false),
            arac_is: AtomicU32::new(0),
            alinamayan: Default::default(),
        });
        let k = c.clone();
        let _ = std::thread::Builder::new().name("araclar".into()).spawn(move || k.arac_dongusu());
        c
    }

    // ---- Ayarlar ----

    pub fn ayar(&self) -> Ayar {
        kilit(&self.kayit).ayar.clone()
    }

    pub fn ayar_degis(&self, f: impl FnOnce(&mut Ayar)) {
        let (once, simdi) = {
            let mut k = kilit(&self.kayit);
            let once = k.ayar.clone();
            f(&mut k.ayar);
            (once, k.ayar.clone())
        };
        if once == simdi {
            return;
        }
        simdi.dili_uygula();
        if once.kisayol != simdi.kisayol {
            self.ileti(WM_KISAYOL, simdi.kisayol as usize, 0);
        }
        self.ayar_yaz();
        if let Some(t) = self.tepsi.get() {
            t.ipucu(gorunen_ad());
        }
        self.cetvel_tazele();
        self.ciz();
    }

    fn dosyaya(&self, ad: &str, m: &str) {
        if let Err(e) = guvenli_yaz(&dosya(ad), m) {
            self.mesaj(ikif!("Kaydedilemedi: {e}", "Could not save: {e}"));
        }
    }

    fn ayar_yaz(&self) {
        // Kilit yazma bitene dek durur: iki iş parçacığı aynı dosyaya aynı anda yazmaz.
        let k = kilit(&self.kayit);
        self.dosyaya("ayar.txt", &k.yaz());
    }

    pub fn tepsi_ilk(&self) -> bool {
        let ilk = !std::mem::replace(&mut kilit(&self.kayit).anlatildi, true);
        if ilk {
            self.ayar_yaz();
        }
        ilk
    }

    pub fn cetvel_yeri(&self) -> Option<CetvelYeri> {
        kilit(&self.kayit).cetvel
    }

    pub fn cetvel_kaydet(&self, y: CetvelYeri) {
        let once = kilit(&self.kayit).cetvel.replace(y);
        if once != Some(y) {
            self.ayar_yaz();
        }
    }

    /// Ekranda bir milimetrenin kaç piksel ettiği; elle ayarlandıysa o geçerli.
    pub fn px_mm(&self, m: &Monitor) -> f32 {
        kilit(&self.kayit).ekran_mm.get(&m.ad).map_or(m.px_mm, |mm| m.alan.en() as f32 / mm)
    }

    pub fn elle_ayarli(&self, m: &Monitor) -> bool {
        kilit(&self.kayit).ekran_mm.contains_key(&m.ad)
    }

    /// `None` ekranın kendi bildirdiği boya döner. Kaydetmek ayrı: sürüklerken disk yorulmasın.
    pub fn ekran_boyu(&self, m: &Monitor, px_mm: Option<f32>) {
        {
            let mut k = kilit(&self.kayit);
            match px_mm {
                Some(p) => k.ekran_mm.insert(m.ad.clone(), m.alan.en() as f32 / p),
                None => k.ekran_mm.remove(&m.ad),
            };
        }
        self.cetvel_tazele();
    }

    pub fn ekran_boyu_kaydet(&self) {
        self.ayar_yaz();
    }

    // ---- Geçmiş ----

    pub fn olculer(&self) -> Vec<Olcu> {
        kilit(&self.olculer).clone()
    }

    pub fn renkler(&self) -> Vec<u32> {
        kilit(&self.renkler).clone()
    }

    fn olculeri(&self, f: impl FnOnce(&mut Vec<Olcu>)) {
        {
            let mut v = kilit(&self.olculer);
            f(&mut v);
            v.truncate(EN_COK);
            let m: String = v.iter().map(|o| o.satir() + "\n").collect();
            self.dosyaya("olculer.txt", &m);
        }
        self.ciz();
    }

    fn renkleri(&self, f: impl FnOnce(&mut Vec<u32>)) {
        {
            let mut v = kilit(&self.renkler);
            f(&mut v);
            v.truncate(EN_COK);
            let m: String = v.iter().map(|c| format!("#{c:06X}\n")).collect();
            self.dosyaya("renkler.txt", &m);
        }
        self.ciz();
    }

    /// Ölçüyü geçmişe koyar; panoya da konduysa `true`.
    pub fn olcu_ekle(&self, o: Olcu) -> bool {
        self.olculeri(|v| {
            if v.first() != Some(&o) {
                v.insert(0, o);
            }
        });
        let a = self.ayar();
        a.oto_kopya && panoya(&o.metin(a.birim))
    }

    /// Rengi en başa koyar (aynısı varsa öne alır) ve kodunu panoya koyar.
    pub fn renk_ekle(&self, c: u32) -> bool {
        self.renkleri(|v| {
            v.retain(|x| *x != c);
            v.insert(0, c);
        });
        panoya(&self.ayar().bicim.yaz(c))
    }

    pub fn olcu_sil(&self, i: usize) {
        self.olculeri(|v| {
            if i < v.len() {
                v.remove(i);
            }
        });
    }

    pub fn olculeri_temizle(&self) {
        self.olculeri(Vec::clear);
    }

    pub fn renk_sil(&self, c: u32) {
        self.renkleri(|v| v.retain(|x| *x != c));
    }

    pub fn renkleri_temizle(&self) {
        self.renkleri(Vec::clear);
    }

    /// Pencereden kopyalama; sonucu ekranda söyler.
    pub fn kopyala(&self, s: &str) {
        if panoya(s) {
            self.mesaj(ikif!("Kopyalandı: {s}", "Copied: {s}"));
        } else {
            self.mesaj(iki("Kopyalanamadı, pano başka programda. Bir daha dene.", "Could not copy, another program is using the clipboard. Try again."));
        }
    }

    // ---- Pencere ----

    pub fn mesaj(&self, s: impl Into<String>) {
        kilit(&self.mesajlar).push(s.into());
        self.ciz();
    }

    pub fn mesajlari_al(&self) -> Vec<String> {
        std::mem::take(&mut kilit(&self.mesajlar))
    }

    /// Pencere görünüyorsa yeniden çizdirir; gizliyken iş çıkarmaz.
    pub fn ciz(&self) {
        let p = kilit(&self.pencere).as_ref().map(|p| (p.tutamac, p.ctx.clone()));
        if let Some((h, ctx)) = p {
            if win::gorunur(h) {
                ctx.request_repaint();
            }
        }
    }

    pub fn one_getir(&self) {
        // Kilit bırakılıp öyle çağrılır: pencere o an aynı kilidi beklerse ikisi de donar.
        let p = kilit(&self.pencere).as_ref().map(|p| (p.tutamac, p.ctx.clone()));
        if let Some((h, ctx)) = p {
            win::one_getir(h);
            ctx.request_repaint();
            return;
        }
        if let Some(a) = kilit(&self.ac).as_ref() {
            let _ = a.send(());
        }
    }

    // ---- Ekran üstü araçlar ----

    fn ileti(&self, m: u32, w: usize, l: isize) {
        let is = self.arac_is.load(Ordering::Acquire);
        if is != 0 {
            unsafe {
                PostThreadMessageW(is, m, w, l);
            }
        }
    }

    /// Aracı açar. `pencereden` doğruysa iş bitince program penceresi geri gelir.
    pub fn komut(&self, k: Komut, pencereden: bool) {
        // İkinci bit: görüntü alınmadan önce menü ya da pencere ekrandan silinsin.
        self.ileti(WM_KOMUT, k.no() as usize, if pencereden { 3 } else { 2 });
    }

    pub fn cetvel_tazele(&self) {
        if self.cetvel_acik.load(Ordering::Relaxed) {
            self.ileti(WM_KOMUT, 100, 0);
        }
    }

    pub fn alinamayan(&self) -> Vec<Komut> {
        kilit(&self.alinamayan).clone()
    }

    fn kisayollari_kur(&self, acik: bool) {
        let mut olmayan = Vec::new();
        for k in Komut::HEPSI {
            unsafe {
                UnregisterHotKey(null_mut(), k.no());
                if acik && RegisterHotKey(null_mut(), k.no(), MOD_CONTROL | MOD_WIN | MOD_NOREPEAT, k.harf()) == 0 {
                    olmayan.push(k);
                }
            }
        }
        *kilit(&self.alinamayan) = olmayan;
        self.ciz();
    }

    fn yap(self: &Arc<Self>, k: Komut, pencereden: bool, bekle: bool) {
        let m = match k {
            Komut::Cetvel => return cetvel::ac_kapat(self),
            Komut::Alan => Mod::Alan,
            Komut::Cizgi => Mod::Cizgi,
            Komut::Renk => Mod::Renk,
        };
        if !secici::ac(self, m, pencereden, bekle) {
            self.mesaj(iki("Ekran görüntüsü alınamadı.", "Could not read the screen."));
            if pencereden {
                self.one_getir();
            }
        }
    }

    fn arac_dongusu(self: Arc<Self>) {
        unsafe {
            let mut m: MSG = std::mem::zeroed();
            // İleti kuyruğu, ilk istek gelmeden kurulsun.
            PeekMessageW(&mut m, null_mut(), WM_APP, WM_APP, PM_NOREMOVE);
            self.arac_is.store(GetCurrentThreadId(), Ordering::Release);
            self.kisayollari_kur(self.ayar().kisayol);
            while GetMessageW(&mut m, null_mut(), 0, 0) > 0 {
                if !m.hwnd.is_null() {
                    TranslateMessage(&m);
                    DispatchMessageW(&m);
                    continue;
                }
                match m.message {
                    WM_KISAYOL => self.kisayollari_kur(m.wParam != 0),
                    WM_KOMUT if m.wParam == 100 => cetvel::tazele(),
                    WM_KOMUT => {
                        if let Some(k) = Komut::coz(m.wParam as i32) {
                            self.yap(k, m.lParam & 1 != 0, m.lParam & 2 != 0);
                        }
                    }
                    WM_HOTKEY => {
                        if let Some(k) = Komut::coz(m.wParam as i32) {
                            self.yap(k, false, false);
                        }
                    }
                    _ => {}
                }
            }
        }
    }

    /// Simgeyi kaldırır ve programı bitirir. Her değişiklik zaten anında kaydedilmiştir.
    pub fn bitir(&self) -> ! {
        if let Some(t) = self.tepsi.get() {
            t.kaldir();
        }
        std::process::exit(0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kayit_gidis_donus() {
        let mut k = Kayit::default();
        k.ayar.birim = Birim::Cm;
        k.ayar.bicim = Bicim::Hsl;
        k.ayar.hosgoru = 30;
        k.ayar.oto_kopya = false;
        k.cetvel = Some(CetvelYeri { x: -200, y: 40, uz: 900, dik: true });
        k.ekran_mm.insert("\\\\.\\DISPLAY1".into(), 531.25);
        assert_eq!(Kayit::oku(&k.yaz()), k);
    }

    #[test]
    fn bozuk_kayit_programi_dusurmez() {
        let k = Kayit::oku("birim=99\nhosgoru=99999\ncetvel=1 2\nekran.X=NaN\nekran.Y=0\n=\ncop\nbicim=-4\n\u{0}\u{1}");
        assert_eq!(k.ayar.birim, Birim::Inc);
        assert_eq!(k.ayar.hosgoru, 120);
        assert!(k.cetvel.is_none() && k.ekran_mm.is_empty());
        assert_eq!(olculeri_oku("k 10 20 3.78\nbozuk\nc 1 2 3").len(), 2);
        assert_eq!(renkleri_oku("#FF8800\nzzz\n#12\n#0a0B0c"), [0xFF8800, 0x0A0B0C]);
    }

    #[test]
    fn renk_yazisi() {
        assert_eq!(renk_coz(" #ff8800 "), Some(0xFF8800));
        assert_eq!(renk_coz("F80"), Some(0xFF8800));
        for s in ["", "#", "ff88", "gggggg", "çilek"] {
            assert_eq!(renk_coz(s), None, "{s}");
        }
    }

    #[test]
    fn kisayol_harfleri() {
        for k in Komut::HEPSI {
            assert!((b'A' as u32..=b'Z' as u32).contains(&k.harf()));
            assert_eq!(Komut::coz(k.no()), Some(k));
        }
    }
}
