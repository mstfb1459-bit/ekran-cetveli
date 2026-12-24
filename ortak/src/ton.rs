//! Kullanıcının seçtiği renkler: bir ana renk ve bir zemin. Ekrandaki bütün
//! tonlar bu ikisinden çıkar ve yazılar her seçimde okunur kalır.

use crate::{
    dil::iki,
    egui::{self, pos2, vec2, Color32, Id, Pos2, Rect, Response, Sense, Stroke, Ui, Vec2, WidgetInfo, WidgetType},
    tema,
};
use std::{
    path::{Path, PathBuf},
    sync::{
        atomic::{AtomicBool, AtomicU32, Ordering::Relaxed},
        OnceLock,
    },
};

/// Sıra: zemin, yan, kart, kart2, kenar, yazi, sonuk, bakir, acik, parlama, koyu.
pub type Takim = [u32; 11];

/// Ortak görünümün ilk renkleri.
pub const TAKIM: Takim =
    [0x14100C, 0x1A130F, 0x211813, 0x2C1F18, 0x402A1E, 0xF7EBE1, 0xB8A090, 0xD9531E, 0xF28C38, 0xFFD0A0, 0x3A1608];

static T: [AtomicU32; 11] = {
    let mut l = [const { AtomicU32::new(0) }; 11];
    let mut i = 0;
    while i < 11 {
        l[i] = AtomicU32::new(TAKIM[i]);
        i += 1;
    }
    l
};
static OZEL: AtomicBool = AtomicBool::new(false);
static KIRLI: AtomicBool = AtomicBool::new(false);
static ANA: AtomicU32 = AtomicU32::new(TAKIM[7]);
static ZEMIN: AtomicU32 = AtomicU32::new(TAKIM[0]);
static YER: OnceLock<(PathBuf, Takim)> = OnceLock::new();

macro_rules! tonlar { ($($ad:ident $i:literal),*) => { $(pub fn $ad() -> Color32 { renk(T[$i].load(Relaxed)) })* } }
tonlar!(zemin 0, yan 1, kart 2, kart2 3, kenar 4, yazi 5, sonuk 6, bakir 7, acik 8, parlama 9, koyu 10);

pub const fn renk(h: u32) -> Color32 {
    Color32::from_rgb((h >> 16) as u8, (h >> 8) as u8, h as u8)
}
pub fn sayi(c: Color32) -> u32 {
    (c.r() as u32) << 16 | (c.g() as u32) << 8 | c.b() as u32
}

/// Kullanıcı kendi rengini seçti mi?
pub fn ozel() -> bool {
    OZEL.load(Relaxed)
}
/// Zemin koyu mu?
pub fn koyu_mu() -> bool {
    zit_beyaz(zemin())
}

// ---- Renk hesabı ----

fn isik(c: Color32) -> f32 {
    let k = |x: u8| {
        let x = x as f32 / 255.0;
        if x <= 0.04045 { x / 12.92 } else { ((x + 0.055) / 1.055).powf(2.4) }
    };
    0.2126 * k(c.r()) + 0.7152 * k(c.g()) + 0.0722 * k(c.b())
}

/// İki rengin ayırt edilme oranı (1..21).
pub fn karsitlik(a: Color32, b: Color32) -> f32 {
    let (a, b) = (isik(a) + 0.05, isik(b) + 0.05);
    if a > b { a / b } else { b / a }
}

fn zit_beyaz(c: Color32) -> bool {
    karsitlik(c, Color32::WHITE) >= karsitlik(c, Color32::BLACK)
}

/// Rengi, zeminden en az `oran` kadar ayrılana dek açar ya da koyultur.
pub fn okunur(c: Color32, zemin: Color32, oran: f32) -> Color32 {
    let uc = if zit_beyaz(zemin) { Color32::WHITE } else { Color32::BLACK };
    (0..=20).map(|i| tema::ara(c, uc, i as f32 / 20.0)).find(|x| karsitlik(*x, zemin) >= oran).unwrap_or(uc)
}

/// Bir dolgunun üstünde okunan yazı rengi.
pub fn ustunde(dolgu: Color32) -> Color32 {
    if karsitlik(dolgu, Color32::WHITE) >= 3.0 { Color32::WHITE } else { renk(0x16_1412) }
}
/// Ana rengin üstündeki yazı.
pub fn ustu() -> Color32 {
    if ozel() { ustunde(bakir()) } else { Color32::WHITE }
}

/// Renkten (açıklık, doygunluk, açı); göze eşit aralıklı Oklab uzayı.
pub fn oklab(c: Color32) -> (f32, f32, f32) {
    let k = |x: u8| {
        let x = x as f32 / 255.0;
        if x <= 0.04045 { x / 12.92 } else { ((x + 0.055) / 1.055).powf(2.4) }
    };
    let (r, g, b) = (k(c.r()), k(c.g()), k(c.b()));
    let l = (0.412_221_46 * r + 0.536_332_55 * g + 0.051_445_995 * b).cbrt();
    let m = (0.211_903_5 * r + 0.680_699_5 * g + 0.107_396_96 * b).cbrt();
    let s = (0.088_302_46 * r + 0.281_718_85 * g + 0.629_978_7 * b).cbrt();
    let (x, y) = (1.977_998_5 * l - 2.428_592_2 * m + 0.450_593_7 * s, 0.025_904_037 * l + 0.782_771_77 * m - 0.808_675_77 * s);
    (0.210_454_26 * l + 0.793_617_8 * m - 0.004_072_047 * s, x.hypot(y), y.atan2(x))
}

pub fn oklabdan(l: f32, c: f32, h: f32) -> Color32 {
    let (a, b) = (c * h.cos(), c * h.sin());
    let u = (l + 0.396_337_78 * a + 0.215_803_76 * b).powi(3);
    let m = (l - 0.105_561_346 * a - 0.063_854_17 * b).powi(3);
    let s = (l - 0.089_484_18 * a - 1.291_485_5 * b).powi(3);
    let k = |x: f32| {
        let x = x.clamp(0.0, 1.0);
        ((if x <= 0.003_130_8 { x * 12.92 } else { 1.055 * x.powf(1.0 / 2.4) - 0.055 }) * 255.0).round() as u8
    };
    Color32::from_rgb(
        k(4.076_741_7 * u - 3.307_711_6 * m + 0.230_969_94 * s),
        k(-1.268_438 * u + 2.609_757_4 * m - 0.341_319_38 * s),
        k(-0.004_196_086_3 * u - 0.703_418_6 * m + 1.707_614_7 * s),
    )
}

/// Bir ana renk ile bir zeminden bütün takımı çıkarır.
pub fn takim(ana: Color32, zemin: Color32) -> Takim {
    let ara = tema::ara;
    let yazi = if zit_beyaz(zemin) { ara(Color32::WHITE, ana, 0.05) } else { ara(Color32::BLACK, zemin, 0.10) };
    let yazi = okunur(yazi, zemin, 5.5);
    // Orta tonlu zeminde kartlar yazıdan uzaklaşır, yoksa yazı boğulur.
    let uc = if karsitlik(yazi, zemin) >= 9.0 { yazi } else if zit_beyaz(zemin) { Color32::BLACK } else { Color32::WHITE };
    let kart2 = ara(zemin, uc, 0.095);
    let koyu = ara(zemin, ana, 0.22);
    let koyu = if karsitlik(yazi, koyu) >= 4.5 { koyu } else { kart2 };
    let zor = if karsitlik(yazi, kart2) < karsitlik(yazi, zemin) { kart2 } else { zemin };
    let bakir = okunur(ana, zemin, 2.0);
    let acik = okunur(ara(ana, yazi, 0.18), zor, 4.0);
    [
        zemin,
        ara(zemin, uc, 0.02),
        ara(zemin, uc, 0.05),
        kart2,
        ara(zemin, yazi, 0.19),
        yazi,
        okunur(ara(zemin, yazi, 0.66), zor, 4.5),
        bakir,
        acik,
        okunur(ara(acik, yazi, 0.5), koyu, 4.5),
        koyu,
    ]
    .map(sayi)
}

fn uygula(ana: u32, zemin: u32) {
    let ilk = YER.get().map_or(TAKIM, |y| y.1);
    let ozel = (ana, zemin) != (ilk[7], ilk[0]);
    let t = if ozel { takim(renk(ana), renk(zemin)) } else { ilk };
    for (y, d) in T.iter().zip(t) {
        y.store(d, Relaxed);
    }
    ANA.store(ana, Relaxed);
    ZEMIN.store(zemin, Relaxed);
    OZEL.store(ozel, Relaxed);
}

fn coz(m: &str) -> Option<(u32, u32)> {
    let al = |ad: &str| {
        let d = m.lines().find_map(|s| s.trim().strip_prefix(ad)?.trim().strip_prefix('=').map(str::trim))?;
        onaltilik(d)
    };
    Some((al("ana")?, al("zemin")?))
}

fn onaltilik(m: &str) -> Option<u32> {
    let m = m.trim().trim_start_matches('#');
    (m.len() == 6 && m.bytes().all(|b| b.is_ascii_hexdigit())).then(|| u32::from_str_radix(m, 16).ok()).flatten()
}

/// Kayıtlı rengi okur; pencere açılmadan bir kez çağrılır.
pub fn kur(klasor: &Path, ilk: Takim) {
    let dosya = klasor.join("renk.txt");
    let (ana, zemin) = std::fs::read_to_string(&dosya).ok().and_then(|m| coz(&m)).unwrap_or((ilk[7], ilk[0]));
    let _ = YER.set((dosya, ilk));
    uygula(ana, zemin);
}

fn kaydet() -> std::io::Result<()> {
    let Some((yer, _)) = YER.get() else { return Ok(()) };
    if !ozel() {
        return match std::fs::remove_file(yer) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e),
            _ => Ok(()),
        };
    }
    if let Some(k) = yer.parent() {
        std::fs::create_dir_all(k)?;
    }
    let gecici = yer.with_extension("yeni");
    std::fs::write(&gecici, format!("ana=#{:06X}\r\nzemin=#{:06X}\r\n", ANA.load(Relaxed), ZEMIN.load(Relaxed)))?;
    std::fs::rename(gecici, yer)
}

// ---- Seçici ----

const HAZIR: [(&str, &str, u32, u32); 8] = [
    ("Deniz", "Ocean", 0x2F8FE0, 0x0C141C),
    ("Orman", "Forest", 0x3FA65A, 0x0D1510),
    ("Mor", "Violet", 0x8E5CF0, 0x130F1C),
    ("Gül", "Rose", 0xE0507E, 0x1A0F14),
    ("Grafit", "Graphite", 0x8FA0B3, 0x121417),
    ("Kâğıt", "Paper", 0xC2541F, 0xF6F1E8),
    ("Gökyüzü", "Sky", 0x1F78C8, 0xEEF4FA),
    ("Nane", "Mint", 0x0F8A6C, 0xEDF6F1),
];

fn cerceve(ui: &Ui, r: &Response, k: Rect, y: f32, secili: bool) {
    let c = if secili { yazi() } else if r.hovered() || r.has_focus() { acik() } else { kenar() };
    ui.painter().rect_stroke(k, y, Stroke::new(if secili { 2.0_f32 } else { 1.0 }, c));
}

fn hazir_kutu(ui: &mut Ui, ad: &str, ana: u32, zem: u32, secili: bool) -> bool {
    let g = ui.painter().layout_no_wrap(ad.into(), tema::yazi(13.0), ustunde(renk(zem)));
    let (k, r) = ui.allocate_exact_size(vec2(g.size().x + 44.0, 34.0), Sense::click());
    r.widget_info(|| WidgetInfo::selected(WidgetType::RadioButton, true, secili, ad));
    let p = ui.painter();
    p.rect_filled(k, 9.0, renk(zem));
    p.circle_filled(pos2(k.left() + 18.0, k.center().y), 8.0, renk(ana));
    p.galley(pos2(k.left() + 32.0, k.center().y - g.size().y / 2.0), g, Color32::WHITE);
    cerceve(ui, &r, k, 9.0, secili);
    r.on_hover_cursor(egui::CursorIcon::PointingHand).clicked()
}

fn hsv(c: u32) -> [f32; 3] {
    let h = egui::ecolor::Hsva::from(renk(c));
    [h.h, h.s, h.v]
}
fn hsvden(h: [f32; 3]) -> Color32 {
    egui::ecolor::Hsva::new(h[0], h[1], h[2], 1.0).into()
}

/// Doygunluk/parlaklık karesi ya da renk şeridi; tıklanan yeri 0..1 döner.
fn alan(ui: &mut Ui, boy: Vec2, ad: &str, n: (usize, usize), yer: Vec2, ton: impl Fn(f32, f32) -> Color32) -> Option<Vec2> {
    let (k, r) = ui.allocate_exact_size(boy, Sense::click_and_drag());
    r.widget_info(|| WidgetInfo::labeled(WidgetType::Slider, true, ad));
    let mut m = egui::Mesh::default();
    for j in 0..=n.1 {
        for i in 0..=n.0 {
            let (x, y) = (i as f32 / n.0 as f32, j as f32 / n.1 as f32);
            m.colored_vertex(k.min + k.size() * vec2(x, y), ton(x, y));
            if i < n.0 && j < n.1 {
                let s = n.0 as u32 + 1;
                let a = j as u32 * s + i as u32;
                m.add_triangle(a, a + 1, a + s);
                m.add_triangle(a + 1, a + s + 1, a + s);
            }
        }
    }
    ui.painter().add(m);
    let c: Pos2 = k.min + k.size() * yer;
    ui.painter().circle(c, 7.0, ton(yer.x, yer.y), Stroke::new(3.0_f32, Color32::BLACK));
    ui.painter().circle_stroke(c, 7.0, Stroke::new(1.6_f32, Color32::WHITE));
    cerceve(ui, &r, k, 2.0, false);
    let p = r.interact_pointer_pos()?;
    let d = (p - k.min) / k.size();
    Some(vec2(d.x.clamp(0.0, 1.0), d.y.clamp(0.0, 1.0)))
}

/// Ayarlar'daki renk bölümü. Renk değişince `true` döner; çağıran görünümü yeniler.
/// Seçim hemen uygulanır, fare bırakılınca kaydedilir.
pub fn secici(ui: &mut Ui) -> bool {
    let ilk = YER.get().map_or(TAKIM, |y| y.1);
    let once = (ANA.load(Relaxed), ZEMIN.load(Relaxed));
    let mut yeni = once;
    ui.spacing_mut().item_spacing = vec2(8.0, 8.0);
    ui.horizontal_wrapped(|ui| {
        for (tr, en, a, z) in std::iter::once(("Programın kendi rengi", "App default", ilk[7], ilk[0])).chain(HAZIR) {
            if hazir_kutu(ui, iki(tr, en), a, z, once == (a, z)) {
                yeni = (a, z);
            }
        }
    });
    ui.add_space(2.0);
    let dar = ui.available_width() < 560.0;
    let mut ikisi = |ui: &mut Ui| {
        for (i, ad) in [iki("Ana renk", "Main color"), iki("Zemin rengi", "Background color")].into_iter().enumerate() {
            let d = if i == 0 { &mut yeni.0 } else { &mut yeni.1 };
            ui.push_id(("renk", i), |ui| {
                ui.vertical(|ui| {
                    ui.set_width(250.0);
                    if let Some(c) = tek_renk(ui, ad, *d) {
                        *d = c;
                    }
                });
            });
            ui.add_space(14.0);
        }
    };
    if dar {
        ui.vertical(&mut ikisi);
    } else {
        ui.horizontal_top(&mut ikisi);
    }
    let degisti = yeni != once;
    if degisti {
        uygula(yeni.0, yeni.1);
        KIRLI.store(true, Relaxed);
        crate::win::baslik_yenile();
        ui.ctx().request_repaint();
    }
    if KIRLI.load(Relaxed) && !ui.input(|i| i.pointer.any_down()) {
        KIRLI.store(false, Relaxed);
        let hata = kaydet().err().map(|e| e.to_string());
        ui.data_mut(|d| d.insert_temp(Id::new("renk_hata"), hata));
    }
    if let Some(e) = ui.data(|d| d.get_temp::<Option<String>>(Id::new("renk_hata"))).flatten() {
        ui.label(egui::RichText::new(crate::ikif!("Renk kaydedilemedi: {e}", "The color could not be saved: {e}")).color(acik()));
    }
    degisti
}

fn tek_renk(ui: &mut Ui, ad: &str, simdi: u32) -> Option<u32> {
    let id = ui.id();
    // Gri ve siyahta renk açısı kaybolmasın diye son yer ayrıca tutulur.
    let mut h = match ui.data(|d| d.get_temp::<(u32, [f32; 3])>(id.with("hsv"))) {
        Some((c, h)) if c == simdi => h,
        _ => hsv(simdi),
    };
    let mut sonuc = None;
    ui.horizontal(|ui| {
        let (k, _) = ui.allocate_exact_size(vec2(26.0, 26.0), Sense::hover());
        ui.painter().rect(k, 7.0, renk(simdi), Stroke::new(1.0_f32, kenar()));
        ui.label(egui::RichText::new(ad).font(tema::kalin(14.0)).color(yazi()));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let kid = id.with("kod");
            let mut m = ui
                .data(|d| d.get_temp::<String>(kid))
                .filter(|_| ui.memory(|b| b.has_focus(kid)))
                .unwrap_or_else(|| format!("#{simdi:06X}"));
            let r = ui.add(
                egui::TextEdit::singleline(&mut m)
                    .id(kid)
                    .desired_width(74.0)
                    .char_limit(7)
                    .text_color(yazi())
                    .margin(egui::Margin::symmetric(8.0, 4.0))
                    .font(tema::yazi(13.5)),
            );
            let yan_ad = crate::ikif!("{ad} kodu", "{ad} code");
            r.widget_info(|| WidgetInfo::labeled(WidgetType::TextEdit, true, &yan_ad));
            if r.changed() {
                if let Some(c) = onaltilik(&m) {
                    h = hsv(c);
                    sonuc = Some(c);
                }
            }
            ui.data_mut(|d| d.insert_temp(kid, m));
        });
    });
    let mut oynadi = false;
    if let Some(d) = alan(ui, vec2(250.0, 104.0), ad, (16, 10), vec2(h[1], 1.0 - h[2]), |x, y| hsvden([h[0], x, 1.0 - y])) {
        (h[1], h[2]) = (d.x, 1.0 - d.y);
        oynadi = true;
    }
    let serit = crate::ikif!("{ad}: renk şeridi", "{ad}: hue");
    if let Some(d) = alan(ui, vec2(250.0, 18.0), &serit, (48, 1), vec2(h[0], 0.5), |x, _| hsvden([x, 1.0, 1.0])) {
        h[0] = d.x.min(0.999);
        // Gri bir renkte şerit bir işe yarasın.
        if h[1] < 0.05 {
            h[1] = 0.6;
        }
        if h[2] < 0.05 {
            h[2] = 0.5;
        }
        oynadi = true;
    }
    if oynadi {
        sonuc = Some(sayi(hsvden(h)));
    }
    ui.data_mut(|d| d.insert_temp(id.with("hsv"), (sonuc.unwrap_or(simdi), h)));
    sonuc
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn her_renkte_yazi_okunur() {
        let d = [0u32, 0x33, 0x66, 0x99, 0xCC, 0xFF];
        let hepsi: Vec<Color32> = (0..216).map(|i| renk(d[i / 36] << 16 | d[i / 6 % 6] << 8 | d[i % 6])).collect();
        for z in &hepsi {
            for a in &hepsi {
                let t = takim(*a, *z).map(renk);
                for (y, zem, en_az) in [(5, 0, 4.5), (5, 2, 4.4), (5, 3, 4.2), (5, 10, 4.2), (6, 0, 4.2), (6, 3, 4.0), (8, 3, 3.7), (9, 10, 4.2), (7, 0, 1.9)] {
                    let k = karsitlik(t[y], t[zem]);
                    assert!(k >= en_az, "ana {a:?} zemin {z:?}: {y}/{zem} = {k}");
                }
                assert!(karsitlik(ustunde(t[7]), t[7]) >= 3.0);
            }
        }
    }

    #[test]
    fn oklab_gider_gelir() {
        for c in [0xD9531E, 0x0F5C57, 0xFFFFFF, 0x000000, 0x8E5CF0] {
            let (l, k, h) = oklab(renk(c));
            let d = oklabdan(l, k, h);
            let e = renk(c);
            assert!(d.r().abs_diff(e.r()) < 2 && d.g().abs_diff(e.g()) < 2 && d.b().abs_diff(e.b()) < 2, "{c:06X} {d:?}");
        }
    }

    #[test]
    fn dosya_cozulur() {
        assert_eq!(coz("ana=#2F8FE0\r\nzemin=0c141c\r\n"), Some((0x2F8FE0, 0x0C141C)));
        assert_eq!(coz("ana=#2F8FE\nzemin=0c141c"), None);
        assert_eq!(coz(""), None);
    }
}
