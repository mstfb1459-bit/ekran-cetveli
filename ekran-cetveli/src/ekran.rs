//! Pencere: araçlar ve ölçü geçmişi, renkler, ayarlar.

use crate::cekirdek::{gorunen_ad, renk_coz, Cekirdek, Komut, AD};
use crate::monitor::{self, Monitor};
use crate::olcum::{karsitlik, ondalik, renk_adi, tonlar, Bicim, Birim, Sekil};
use corseus_ortak::{
    dil::{self, iki},
    eframe,
    egui::{
        self, pos2, text::LayoutJob, vec2, Align, Align2, Color32, FontId, Galley, Id, Key, LayerId, Layout, Margin, Order,
        Painter, Pos2, Rect, Response, Sense, Stroke, Ui, UiBuilder, ViewportCommand,
    },
    ikif,
    kup::Kup,
    tema::{self, ikon, Tur, ACIK, BAKIR, KART2, KENAR, KOYU, PARLAMA, SONUK, YAN, YAZI, ZEMIN},
    win,
};
use std::{
    collections::VecDeque,
    sync::{atomic::Ordering, Arc},
    time::Duration,
};

pub const BOY: [f32; 2] = [1000.0, 680.0];
pub const EN_AZ: [f32; 2] = [900.0, 580.0];
const YAN_EN: f32 = 212.0;
const LOGO_YARI: f32 = 17.5;
const KOPYALA: &str = "\u{E8C8}";
const PALET: &str = "\u{E790}";
const CETVEL: &str = "\u{ECC6}";
/// Kredi kartının eni: her cüzdanda bulunan, boyu dünyada aynı olan şey.
const KART_MM: f32 = 85.6;
const KART_BOY_MM: f32 = 53.98;

#[derive(Clone, Copy, PartialEq)]
enum Sayfa {
    Olc,
    Renkler,
    Ayarlar,
}

#[derive(Clone, Copy, PartialEq)]
enum Sor {
    Olculer,
    Renkler,
}

pub struct Ekran {
    c: Arc<Cekirdek>,
    tutamac: isize,
    sayfa: Sayfa,
    sayfa_t: f32,
    secili_renk: Option<u32>,
    renk_yazi: String,
    sor: Option<Sor>,
    monitor: Option<Monitor>,
    monitor_saat: f64,
    mesajlar: VecDeque<(String, f64)>,
    acilis: Option<f32>,
    kapanis: Option<f32>,
    kup_saat: f32,
    acilista: bool,
    baslik_en: bool,
}

fn renge(c: u32) -> Color32 {
    Color32::from_rgb((c >> 16) as u8, (c >> 8) as u8, c as u8)
}

/// Tek satıra sığmayan metni üç noktayla keser.
fn kisalt(p: &Painter, metin: &str, font: FontId, renk: Color32, en: f32) -> Arc<Galley> {
    let mut j = LayoutJob::simple_singleline(metin.replace(['\n', '\r'], " "), font, renk);
    j.wrap.max_width = en.max(10.0);
    j.wrap.max_rows = 1;
    j.wrap.break_anywhere = true;
    p.layout_job(j)
}

fn satir_yaz(p: &Painter, sol_orta: Pos2, metin: &str, font: FontId, renk: Color32, en: f32) {
    let g = kisalt(p, metin, font, renk, en);
    p.galley(pos2(sol_orta.x, sol_orta.y - g.size().y * 0.5), g, renk);
}

/// Araçların çizgi simgeleri; hazır yazı tipinde tam karşılıkları yok.
fn arac_simgesi(p: &Painter, k: Komut, o: Pos2, r: f32, renk: Color32) {
    let s = Stroke::new(1.8_f32, renk);
    match k {
        Komut::Alan => {
            // Dört köşe işareti.
            for (x, y) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
                let q = o + vec2(x * r, y * r * 0.78);
                p.line_segment([q, q - vec2(x * r * 0.6, 0.0)], s);
                p.line_segment([q, q - vec2(0.0, y * r * 0.5)], s);
            }
        }
        Komut::Cizgi => {
            let (a, b) = (o + vec2(-r * 0.85, r * 0.7), o + vec2(r * 0.85, -r * 0.7));
            p.line_segment([a, b], s);
            p.circle_filled(a, 3.2, renk);
            p.circle_filled(b, 3.2, renk);
        }
        Komut::Renk => {
            p.circle_stroke(o, r * 0.86, s);
            p.circle_filled(o, r * 0.4, renk);
        }
        Komut::Cetvel => {
            let q = Rect::from_center_size(o, vec2(r * 2.1, r * 1.0));
            p.rect_stroke(q, 3.0, s);
            for i in 1..6 {
                let x = q.left() + q.width() * i as f32 / 6.0;
                p.line_segment([pos2(x, q.top()), pos2(x, q.top() + if i % 2 == 0 { r * 0.55 } else { r * 0.32 })], Stroke::new(1.3_f32, renk));
            }
        }
    }
}

impl Ekran {
    pub fn yeni(cc: &eframe::CreationContext<'_>, c: Arc<Cekirdek>) -> Ekran {
        tema::kur(&cc.egui_ctx);
        let tutamac = win::tutamac(cc);
        win::koyu_baslik(tutamac);
        monitor::sigdir(tutamac);
        *c.pencere.lock().unwrap() = Some(crate::cekirdek::Pencerem { ctx: cc.egui_ctx.clone(), tutamac });
        let a = c.ayar();
        Ekran {
            tutamac,
            sayfa: Sayfa::Olc,
            sayfa_t: 1.0,
            secili_renk: None,
            renk_yazi: String::new(),
            sor: None,
            monitor: None,
            monitor_saat: f64::NEG_INFINITY,
            mesajlar: VecDeque::new(),
            acilis: (!a.az_hareket).then_some(0.0),
            kapanis: None,
            kup_saat: 0.0,
            acilista: win::acilista_mi(AD),
            baslik_en: dil::ingilizce(),
            c,
        }
    }

    fn kup(&self, p: &Painter, merkez: Pos2, yari: f32, parla: f32) {
        tema::kup_ciz(p, &Kup { merkez: (merkez.x, merkez.y), yari, saat: self.kup_saat, duvar: 1.0, parla }, 1.0);
    }

    fn sayfaya(&mut self, s: Sayfa) {
        if self.sayfa != s {
            self.sayfa = s;
            self.sayfa_t = 0.0;
        }
    }

    fn cikisa_basla(&mut self, az_hareket: bool) {
        if az_hareket {
            self.c.bitir();
        }
        self.kapanis.get_or_insert(0.0);
    }

    fn baslat(&mut self, k: Komut) {
        if k == Komut::Cetvel {
            self.c.komut(k, false);
            return;
        }
        // Renk alınınca sonuç doğru sayfada dursun.
        if k == Komut::Renk {
            self.secili_renk = None;
        }
        win::gizle(self.tutamac);
        self.c.komut(k, true);
    }

    // ---- Yan menü ----

    fn yan(&mut self, ui: &mut Ui, gor: impl Fn(usize) -> f32, logo_ciz: bool) -> Pos2 {
        let (q, r) = ui.allocate_exact_size(vec2(ui.available_width(), 58.0), Sense::hover());
        let logo = pos2(q.left() + 26.0, q.center().y);
        let h = tema::yumusak(ui.ctx().animate_bool_with_time(r.id.with("l"), r.hovered(), 0.3));
        ui.set_opacity(gor(0));
        satir_yaz(ui.painter(), pos2(q.left() + 60.0, q.center().y), gorunen_ad(), tema::kalin(17.5), YAZI, q.width() - 60.0);
        if logo_ciz {
            ui.set_opacity(1.0);
            self.kup(ui.painter(), logo, LOGO_YARI + 2.5 * h, h);
        }
        ui.add_space(12.0);
        for (i, (s, ik, ad)) in [
            (Sayfa::Olc, CETVEL, iki("Ölç", "Measure")),
            (Sayfa::Renkler, PALET, iki("Renkler", "Colors")),
            (Sayfa::Ayarlar, ikon::AYAR, iki("Ayarlar", "Settings")),
        ]
        .into_iter()
        .enumerate()
        {
            ui.set_opacity(gor(1 + i));
            if tema::menu_satiri(ui, ik, ad, self.sayfa == s).clicked() {
                self.sayfaya(s);
            }
        }
        ui.set_opacity(gor(4));
        // Alt kart: her programda çalışan kısayollar.
        let alt = ui.max_rect();
        let k = Rect::from_min_max(pos2(alt.left(), alt.bottom() - 178.0), alt.max);
        let p = ui.painter();
        p.rect(k, 14.0, tema::KART, Stroke::new(1.0_f32, KENAR));
        let sol = k.left() + 14.0;
        let en = k.width() - 28.0;
        p.text(pos2(sol, k.top() + 20.0), Align2::LEFT_CENTER, iki("Kısayollar", "Shortcuts"), tema::kalin(13.0), ACIK);
        let acik = self.c.ayar().kisayol;
        let olmayan = self.c.alinamayan();
        for (i, km) in Komut::HEPSI.into_iter().enumerate() {
            let y = k.top() + 47.0 + i as f32 * 33.0;
            let calisir = acik && !olmayan.contains(&km);
            let koyu = if calisir { 1.0 } else { 0.5 };
            satir_yaz(p, pos2(sol, y - 7.0), km.tus(), tema::kalin(12.5), YAZI.gamma_multiply(koyu), en);
            satir_yaz(p, pos2(sol, y + 8.0), km.ad(), tema::yazi(11.5), SONUK.gamma_multiply(koyu), en);
        }
        logo
    }

    // ---- Ölç ----

    fn olc_sayfasi(&mut self, ui: &mut Ui) {
        let a = self.c.ayar();
        baslik_satiri(ui, iki("Ölç", "Measure"), |ui| {
            ui.spacing_mut().item_spacing.x = 4.0;
            for b in Birim::HEPSI.into_iter().rev() {
                if cip(ui, b.ad(), a.birim == b, 46.0).clicked() {
                    self.c.ayar_degis(|x| x.birim = b);
                }
            }
            ui.add_space(6.0);
            ui.label(egui::RichText::new(iki("Birim", "Unit")).font(tema::yazi(14.0)).color(SONUK));
        });
        ui.add_space(8.0);
        let olmayan = self.c.alinamayan();
        if a.kisayol && !olmayan.is_empty() {
            let t: Vec<&str> = olmayan.iter().map(|k| k.tus()).collect();
            let m = ikif!(
                "{} başka programda, o kısayol çalışmaz. Düğmeler çalışır.",
                "{} is taken by another program. The buttons still work.",
                t.join(", ")
            );
            let (b, _) = ui.allocate_exact_size(vec2(ui.available_width(), 38.0), Sense::hover());
            ui.painter().rect(b, 10.0, KOYU, Stroke::new(1.0_f32, BAKIR));
            satir_yaz(ui.painter(), pos2(b.left() + 14.0, b.center().y), &m, tema::yazi(13.0), PARLAMA, b.width() - 28.0);
            ui.add_space(8.0);
        }
        let cetvel = self.c.cetvel_acik.load(Ordering::Relaxed);
        let en = (ui.available_width() - 36.0) / 4.0;
        let mut sec = None;
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 12.0;
            for k in Komut::HEPSI {
                if arac_karti(ui, k, en, k == Komut::Cetvel && cetvel).clicked() {
                    sec = Some(k);
                }
            }
        });
        if let Some(k) = sec {
            self.baslat(k);
        }
        ui.add_space(14.0);
        let v = self.c.olculer();
        ui.horizontal(|ui| {
            ui.set_height(32.0);
            ui.label(egui::RichText::new(iki("Son ölçüler", "Recent measurements")).font(tema::kalin(15.0)).color(ACIK));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let r = ui.add_enabled_ui(!v.is_empty(), |ui| tema::dugme(ui, ikon::SIL, iki("Hepsini sil", "Delete all"), Tur::Sade, 30.0, 0.0));
                if r.inner.clicked() {
                    self.sor = Some(Sor::Olculer);
                }
            });
        });
        ui.add_space(4.0);
        if v.is_empty() {
            ui.add_space(30.0);
            ui.vertical_centered(|ui| {
                ui.label(egui::RichText::new(iki("Henüz ölçü yok. Yukarıdan bir araç seç, ekran donar, ölçersin.", "Nothing measured yet. Pick a tool above, the screen freezes and you measure.")).font(tema::yazi(14.5)).color(SONUK));
            });
            return;
        }
        egui::ScrollArea::vertical().id_salt("olculer").auto_shrink([false, false]).show_rows(ui, 50.0, v.len(), |ui, aralik| {
            ui.spacing_mut().item_spacing.y = 8.0;
            for i in aralik {
                let o = v[i];
                let en = ui.available_width() - 8.0;
                let (q, r) = ui.allocate_exact_size(vec2(en, 50.0), Sense::hover());
                let h = tema::yumusak(ui.ctx().animate_bool_with_time(r.id.with("u"), r.hovered(), 0.2));
                let p = ui.painter();
                p.rect(q, 12.0, tema::ara(tema::KART, KART2, h * 0.7), Stroke::new(1.0_f32, KENAR));
                arac_simgesi(p, if o.sekil == Sekil::Kutu { Komut::Alan } else { Komut::Cizgi }, pos2(q.left() + 28.0, q.center().y), 10.0, ACIK);
                let m = o.metin(a.birim);
                satir_yaz(p, pos2(q.left() + 54.0, q.center().y), &m, tema::kalin(16.0), YAZI, 172.0);
                satir_yaz(p, pos2(q.left() + 232.0, q.center().y), &o.alt(a.birim), tema::yazi(13.0), SONUK, q.width() - 232.0 - 92.0);
                let alan = Rect::from_min_max(pos2(q.right() - 90.0, q.top()), pos2(q.right() - 10.0, q.bottom()));
                let mut u = ui.new_child(UiBuilder::new().max_rect(alan).id_salt(("olcu", i)).layout(Layout::right_to_left(Align::Center)));
                u.spacing_mut().item_spacing.x = 4.0;
                if tema::ikon_dugme(&mut u, ikon::SIL, &ikif!("{m}: sil", "{m}: delete"), Tur::Sade, 34.0, false).clicked() {
                    self.c.olcu_sil(i);
                }
                if tema::ikon_dugme(&mut u, KOPYALA, &ikif!("{m}: kopyala", "{m}: copy"), Tur::Sade, 34.0, false).clicked() {
                    self.c.kopyala(&m);
                }
            }
        });
    }

    // ---- Renkler ----

    fn renk_sayfasi(&mut self, ui: &mut Ui) {
        let v = self.c.renkler();
        baslik_satiri(ui, iki("Renkler", "Colors"), |ui| {
            if tema::dugme(ui, PALET, iki("Renk al", "Pick a color"), Tur::Ana, 36.0, 0.0).clicked() {
                self.baslat(Komut::Renk);
            }
            let r = ui.add_enabled_ui(!v.is_empty(), |ui| tema::dugme(ui, ikon::SIL, iki("Hepsini sil", "Delete all"), Tur::Sade, 34.0, 0.0));
            if r.inner.clicked() {
                self.sor = Some(Sor::Renkler);
            }
        });
        ui.add_space(10.0);
        // Elde kodu olan renk de eklenebilsin.
        ui.horizontal(|ui| {
            let k = tema::kutu(ui, Id::new("renk_kodu"), &mut self.renk_yazi, iki("Renk kodu yaz, örneğin #F28C38", "Type a color code, like #F28C38"), ui.available_width() - 100.0, 16);
            let girildi = k.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter));
            let cozulen = renk_coz(&self.renk_yazi);
            let r = ui.add_enabled_ui(cozulen.is_some(), |ui| tema::dugme(ui, ikon::EKLE, iki("Ekle", "Add"), Tur::Yan, 36.0, 88.0));
            if r.inner.clicked() || (girildi && cozulen.is_some()) {
                if let Some(c) = cozulen {
                    self.c.renk_ekle(c);
                    self.secili_renk = Some(c);
                    self.renk_yazi.clear();
                }
            } else if girildi && !self.renk_yazi.trim().is_empty() {
                self.c.mesaj(iki("Bu bir renk kodu değil. #F28C38 gibi yaz.", "That is not a color code. Type it like #F28C38."));
            }
        });
        ui.add_space(10.0);
        let Some(ilk) = v.first().copied() else {
            ui.add_space(50.0);
            ui.vertical_centered(|ui| {
                ui.label(egui::RichText::new(iki("Henüz renk yok. \"Renk al\" ile ekrandan bir renk seç.", "No colors yet. Use \"Pick a color\" to grab one from the screen.")).font(tema::yazi(14.5)).color(SONUK));
            });
            return;
        };
        let c = self.secili_renk.filter(|c| v.contains(c)).unwrap_or(ilk);
        self.renk_ayrinti(ui, c);
        ui.add_space(12.0);
        ui.label(egui::RichText::new(ikif!("Aldığın renkler ({})", "Your colors ({})", v.len())).font(tema::kalin(15.0)).color(ACIK));
        ui.add_space(4.0);
        egui::ScrollArea::vertical().id_salt("renkler").auto_shrink([false, false]).show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = vec2(10.0, 10.0);
                for x in &v {
                    let ad = Bicim::Hex.yaz(*x);
                    let (q, r) = ui.allocate_exact_size(vec2(84.0, 66.0), Sense::click());
                    r.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::Button, true, *x == c, &ad));
                    let h = tema::yumusak(ui.ctx().animate_bool_with_time(r.id.with("u"), r.hovered() || r.has_focus(), 0.2));
                    let p = ui.painter();
                    let kenar = if *x == c { ACIK } else { tema::ara(KENAR, BAKIR, h) };
                    p.rect(q, 11.0, tema::KART, Stroke::new(if *x == c { 2.0_f32 } else { 1.0 }, kenar));
                    p.rect(Rect::from_min_max(q.min + vec2(6.0, 6.0), pos2(q.right() - 6.0, q.bottom() - 22.0)), 7.0, renge(*x), Stroke::new(1.0_f32, KENAR));
                    p.text(pos2(q.center().x, q.bottom() - 12.0), Align2::CENTER_CENTER, &ad, tema::yazi(12.0), tema::ara(SONUK, YAZI, h));
                    if r.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                        self.secili_renk = Some(*x);
                    }
                }
            });
        });
    }

    fn renk_ayrinti(&mut self, ui: &mut Ui, c: u32) {
        let en = ui.available_width() - 8.0;
        let (q, _) = ui.allocate_exact_size(vec2(en, 226.0), Sense::hover());
        let p = ui.painter();
        p.rect(q, 16.0, tema::KART, Stroke::new(1.0_f32, KENAR));
        // Solda rengin kendisi, içinde adı.
        let b = Rect::from_min_size(q.min + vec2(14.0, 14.0), vec2((q.width() * 0.62 - 268.0).clamp(112.0, 170.0), 146.0));
        p.rect(b, 12.0, renge(c), Stroke::new(1.0_f32, KENAR));
        let yazi = if karsitlik(c, 0xFFFFFF) >= karsitlik(c, 0) { Color32::WHITE } else { Color32::BLACK };
        satir_yaz(p, pos2(b.left() + 14.0, b.bottom() - 20.0), renk_adi(c), tema::kalin(15.0), yazi, b.width() - 28.0);
        // Rengin kodları; bir tıkla kopyalanır.
        let sol = b.right() + 18.0;
        let orta = q.left() + q.width() * 0.62;
        for (i, bc) in Bicim::HEPSI.into_iter().enumerate() {
            let y = b.top() + 16.0 + i as f32 * 38.0;
            let m = bc.yaz(c);
            p.text(pos2(sol, y), Align2::LEFT_CENTER, bc.ad(), tema::kalin(12.5), SONUK);
            satir_yaz(p, pos2(sol + 42.0, y), &m, tema::kalin(14.5), YAZI, orta - sol - 42.0 - 40.0);
        }
        let mut kopya = None;
        for (i, bc) in Bicim::HEPSI.into_iter().enumerate() {
            let y = b.top() + 16.0 + i as f32 * 38.0;
            let r = Rect::from_center_size(pos2(orta - 16.0, y), vec2(32.0, 32.0));
            let mut u = ui.new_child(UiBuilder::new().max_rect(r).id_salt(("bicim", i)));
            if tema::ikon_dugme(&mut u, KOPYALA, &ikif!("{} kopyala", "Copy {}", bc.ad()), Tur::Sade, 32.0, false).clicked() {
                kopya = Some(bc.yaz(c));
            }
        }
        let p = ui.painter();
        let sag = orta + 18.0;
        let sag_en = q.right() - 14.0 - sag;
        satir_yaz(p, pos2(sag, b.top() + 10.0), iki("Üstünde yazı okunur mu?", "Is text readable on it?"), tema::kalin(13.0), ACIK, sag_en);
        for (i, (y, ad)) in [(0xFFFFFF, iki("Beyaz yazı", "White text")), (0x000000, iki("Siyah yazı", "Black text"))].into_iter().enumerate() {
            let k = karsitlik(c, y);
            let hukum = if k >= 4.5 {
                iki("rahat okunur", "easy to read")
            } else if k >= 3.0 {
                iki("yalnız büyük yazı", "large text only")
            } else {
                iki("zor okunur", "hard to read")
            };
            let kutu = Rect::from_min_size(pos2(sag, b.top() + 26.0 + i as f32 * 60.0), vec2(sag_en, 54.0));
            p.rect(kutu, 10.0, renge(c), Stroke::new(1.0_f32, KENAR));
            satir_yaz(p, pos2(kutu.left() + 12.0, kutu.center().y - 9.0), ad, tema::kalin(14.0), renge(y), sag_en - 24.0);
            satir_yaz(p, pos2(kutu.left() + 12.0, kutu.center().y + 11.0), &format!("{}:1  ·  {hukum}", ondalik(k, 1)), tema::yazi(12.0), renge(y), sag_en - 24.0);
        }
        // Tonlar: tıklayınca kodu kopyalanır.
        let ty = q.bottom() - 50.0;
        let sil_en = 44.0;
        let t_en = (q.width() - 28.0 - sil_en - 8.0) / 7.0;
        for (i, t) in tonlar(c).into_iter().enumerate() {
            let r = Rect::from_min_size(pos2(q.left() + 14.0 + i as f32 * t_en, ty), vec2(t_en - 6.0, 36.0));
            let kod = self.c.ayar().bicim.yaz(t);
            let y = ui.interact(r, ui.id().with(("ton", i)), Sense::click());
            y.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, ikif!("Ton {kod}", "Shade {kod}")));
            let h = tema::yumusak(ui.ctx().animate_bool_with_time(y.id.with("u"), y.hovered() || y.has_focus(), 0.2));
            ui.painter().rect(r.expand(h * 1.5), 8.0, renge(t), Stroke::new(1.0_f32 + h, tema::ara(KENAR, PARLAMA, h)));
            if y.on_hover_text(ikif!("{kod}: tıkla, kopyala", "{kod}: click to copy")).on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                kopya = Some(kod);
            }
        }
        let r = Rect::from_min_size(pos2(q.right() - 14.0 - 36.0, ty), vec2(36.0, 36.0));
        let mut u = ui.new_child(UiBuilder::new().max_rect(r).id_salt("renk_sil"));
        if tema::ikon_dugme(&mut u, ikon::SIL, iki("Bu rengi listeden sil", "Delete this color"), Tur::Sade, 36.0, false).clicked() {
            self.c.renk_sil(c);
            self.secili_renk = None;
        }
        if let Some(k) = kopya {
            self.c.kopyala(&k);
        }
    }

    // ---- Ayarlar ----

    fn ayar_sayfasi(&mut self, ui: &mut Ui) {
        baslik_satiri(ui, iki("Ayarlar", "Settings"), |_| {});
        ui.add_space(6.0);
        let once = self.c.ayar();
        let mut a = once.clone();
        egui::ScrollArea::vertical().id_salt("ayarlar").auto_shrink([false, false]).show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 12.0;
            // Adı iki dilde yazar: yanlış dilde açan kişi de bulabilsin.
            bolum(ui, "Dil / Language", |ui| {
                satir(ui, iki("Programın dili", "App language"), iki("Seçince her yer hemen değişir", "Everything switches right away"), |ui| {
                    ui.spacing_mut().item_spacing.x = 4.0;
                    for (no, ad) in [(2, "English"), (1, "Türkçe")] {
                        if cip(ui, ad, dil::ingilizce() == (no == 2), 73.0).clicked() {
                            a.dil = no;
                        }
                    }
                });
            });
            bolum(ui, iki("Ölçerken", "While measuring"), |ui| {
                satir(ui, iki("Ölçüyü kendiliğinden kopyala", "Copy the measurement automatically"), iki("Ölçer ölçmez istediğin yere yapıştırırsın", "Ready to paste as soon as you measure"), |ui| {
                    tema::anahtar(ui, &mut a.oto_kopya, iki("Ölçüyü kendiliğinden kopyala", "Copy the measurement automatically"));
                });
                satir(ui, iki("Kenarları kendiliğinden bul", "Find edges automatically"), iki("Bir düğmenin ya da resmin üstüne gelince boyunu gösterir", "Point at a button or picture to see its size"), |ui| {
                    tema::anahtar(ui, &mut a.oto_kenar, iki("Kenarları kendiliğinden bul", "Find edges automatically"));
                });
                satir(ui, iki("Kenar hassasiyeti", "Edge tolerance"), iki("Küçük sayı en ufak renk farkında durur, büyük sayı geçişleri atlar", "Low stops at tiny color changes, high skips over gradients"), |ui| {
                    ui.add_enabled_ui(a.oto_kenar, |ui| tema::sayac(ui, &mut a.hosgoru, 4, 120, 4, iki("Kenar hassasiyeti", "Edge tolerance"), |n| n.to_string()));
                });
                satir(ui, iki("Büyüteci göster", "Show the magnifier"), iki("İmlecin altını büyütür; renk alırken hep açıktır", "Enlarges what is under the cursor; always on for colors"), |ui| {
                    tema::anahtar(ui, &mut a.buyutec, iki("Büyüteci göster", "Show the magnifier"));
                });
                satir(ui, iki("Renk kodu biçimi", "Color code format"), iki("Renk alınca bu biçimde kopyalanır", "Picked colors are copied in this format"), |ui| {
                    ui.spacing_mut().item_spacing.x = 3.0;
                    for b in Bicim::HEPSI.into_iter().rev() {
                        if cip(ui, b.ad(), a.bicim == b, 46.0).clicked() {
                            a.bicim = b;
                        }
                    }
                });
            });
            bolum(ui, iki("Gerçek boy (cm ve inç)", "Real size (cm and inches)"), |ui| self.gercek_boy(ui));
            bolum(ui, iki("Program", "App"), |ui| {
                satir(ui, iki("Kısayollar açık", "Shortcuts on"), iki("Ctrl + Win ile A, W, R ve Y her programda çalışır", "Ctrl + Win with A, W, R and Y work everywhere"), |ui| {
                    tema::anahtar(ui, &mut a.kisayol, iki("Kısayollar açık", "Shortcuts on"));
                });
                satir(ui, iki("Kapatınca saatin yanında çalışsın", "Keep running next to the clock when closed"), iki("Kısayollar pencere kapalıyken de çalışır", "Shortcuts keep working while the window is closed"), |ui| {
                    tema::anahtar(ui, &mut a.tepsi, iki("Kapatınca saatin yanında çalışsın", "Keep running next to the clock when closed"));
                });
                satir(ui, iki("Windows ile başlasın", "Start with Windows"), iki("Bilgisayar açılınca saatin yanında hazır bekler", "Waits next to the clock when the PC starts"), |ui| {
                    if tema::anahtar(ui, &mut self.acilista, iki("Windows ile başlasın", "Start with Windows")).changed() {
                        if let Err(e) = win::acilista_yap(AD, self.acilista) {
                            self.c.mesaj(e);
                        }
                        self.acilista = win::acilista_mi(AD);
                    }
                });
                satir(ui, iki("Hareketi azalt", "Reduce motion"), iki("Küp durur, geçişler kapanır, bilgisayar daha az yorulur", "Stops the cube and transitions, lighter on the PC"), |ui| {
                    tema::anahtar(ui, &mut a.az_hareket, iki("Hareketi azalt", "Reduce motion"));
                });
            });
        });
        if a != once {
            self.c.ayar_degis(|x| *x = a);
        }
    }

    /// Kartı ekrana dayayıp boyu ayarlama.
    fn gercek_boy(&mut self, ui: &mut Ui) {
        let Some(m) = self.monitor.clone() else { return };
        let ppp = ui.ctx().pixels_per_point();
        let px_mm = self.c.px_mm(&m);
        let elle = self.c.elle_ayarli(&m);
        let durum = if elle {
            iki("elle ayarlandı", "set by hand")
        } else if m.gercek {
            iki("ekranın bildirdiği boy kullanılıyor", "using the size the screen reports")
        } else {
            iki("ekran boyunu bildirmiyor, tahmin kullanılıyor", "the screen does not report its size, using a guess")
        };
        let en = ui.available_width();
        let y = vec2(KART_MM, KART_BOY_MM) * px_mm / ppp;
        let (q, _) = ui.allocate_exact_size(vec2(en, 40.0), Sense::hover());
        let p = ui.painter();
        satir_yaz(p, pos2(q.left(), q.top() + 9.0), iki("Banka kartını ekrandaki karta daya, boyları aynı olana dek ayarla.", "Hold a bank card against the one below and adjust until they match."), tema::yazi(14.0), YAZI, en);
        satir_yaz(p, pos2(q.left(), q.top() + 29.0), &format!("{}  ·  {durum}", m.kisa()), tema::yazi(12.5), SONUK, en);
        ui.horizontal(|ui| {
            // Yüzde birlik adımlar: 85,6 mm üzerinde bir pikselden küçük.
            let mut v = px_mm;
            let r = kaydirac(ui, &mut v, (m.px_mm * 0.6, m.px_mm * 1.6), (ui.available_width() - 150.0).min(420.0), iki("Kart boyu", "Card size"));
            if r.changed() {
                self.c.ekran_boyu(&m, Some(v));
            }
            if r.drag_stopped() || (r.changed() && !r.dragged()) {
                self.c.ekran_boyu_kaydet();
            }
            let r = ui.add_enabled_ui(elle, |ui| tema::dugme(ui, ikon::SIFIRLA, iki("Sıfırla", "Reset"), Tur::Yan, 32.0, 0.0));
            if r.inner.clicked() {
                self.c.ekran_boyu(&m, None);
                self.c.ekran_boyu_kaydet();
            }
        });
        // Kart en altta: boyu değişince kaydırma çubuğu elin altından kaymaz.
        ui.add_space(6.0);
        let (q, _) = ui.allocate_exact_size(vec2(en, y.y + 4.0), Sense::hover());
        let p = ui.painter();
        let k = Rect::from_min_size(q.min, y);
        // Köşe yarıçapı da gerçek karttaki gibi 3,18 mm.
        p.rect(k, 3.18 * px_mm / ppp, KOYU, Stroke::new(1.5_f32, ACIK));
        let s = Rect::from_min_size(k.min + vec2(y.x * 0.10, y.y * 0.36), vec2(y.x * 0.13, y.y * 0.19));
        p.rect(s, 4.0, BAKIR, Stroke::new(1.0_f32, PARLAMA));
        p.text(pos2(k.left() + y.x * 0.10, k.bottom() - y.y * 0.17), Align2::LEFT_CENTER, ikif!("{} mm", "{} mm", ondalik(KART_MM, 1)), tema::kalin(14.0), PARLAMA);
    }

    fn mesajlari_goster(&mut self, ctx: &egui::Context) {
        let t = ctx.input(|i| i.time);
        for m in self.c.mesajlari_al() {
            self.mesajlar.push_back((m, t));
        }
        while self.mesajlar.len() > 1 || self.mesajlar.front().is_some_and(|m| t - m.1 > 4.0) {
            self.mesajlar.pop_front();
        }
        if self.mesajlar.is_empty() {
            return;
        }
        ctx.request_repaint_after(Duration::from_millis(33));
        egui::Area::new(Id::new("haber"))
            .order(Order::Foreground)
            .interactable(false)
            // Yan menünün boş yeri: hiçbir düğmenin üstüne gelmez.
            .anchor(Align2::LEFT_BOTTOM, vec2(13.0, -204.0))
            .show(ctx, |ui| {
                for (m, b) in &self.mesajlar {
                    let y = (t - b) as f32;
                    ui.set_opacity(tema::yumusak((y / 0.25).min((4.0 - y) / 0.5)));
                    egui::Frame::none()
                        .fill(KOYU)
                        .stroke(Stroke::new(1.0_f32, BAKIR))
                        .rounding(12.0)
                        .inner_margin(Margin::symmetric(13.0, 10.0))
                        .show(ui, |ui| {
                            ui.set_width(158.0);
                            let m = egui::RichText::new(m).font(tema::yazi(13.5)).color(PARLAMA);
                            ui.add(egui::Label::new(m).selectable(false));
                        });
                }
            });
    }

    fn sorulari_goster(&mut self, ctx: &egui::Context) {
        let Some(s) = self.sor else { return };
        let (b, m) = match s {
            Sor::Olculer => (iki("Bütün ölçüler silinsin mi?", "Delete all measurements?"), iki("Listedeki ölçülerin hepsi gider, geri gelmez.", "Everything in the list is removed for good.")),
            Sor::Renkler => (iki("Bütün renkler silinsin mi?", "Delete all colors?"), iki("Aldığın renklerin hepsi gider, geri gelmez.", "All your picked colors are removed for good.")),
        };
        match tema::onay(ctx, b, m, iki("Hepsini sil", "Delete all")) {
            Some(true) => {
                match s {
                    Sor::Olculer => self.c.olculeri_temizle(),
                    Sor::Renkler => self.c.renkleri_temizle(),
                }
                self.sor = None;
            }
            Some(false) => self.sor = None,
            None => {}
        }
    }
}

fn arac_karti(ui: &mut Ui, k: Komut, en: f32, acik: bool) -> Response {
    let (q, r) = ui.allocate_exact_size(vec2(en, 128.0), Sense::click());
    r.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::Button, true, acik, k.ad()));
    let c = ui.ctx();
    let h = tema::yumusak(c.animate_bool_with_time(r.id.with("u"), r.hovered() || r.has_focus(), 0.22)).max(acik as u8 as f32);
    let b = c.animate_bool_with_time(r.id.with("b"), r.is_pointer_button_down_on(), 0.08);
    let q = q.shrink(b * 1.5);
    let p = ui.painter();
    p.rect(q, 16.0, tema::ara(tema::KART, KOYU, h), Stroke::new(1.0_f32 + h * 0.5, tema::ara(KENAR, ACIK, h)));
    arac_simgesi(p, k, pos2(q.left() + 34.0, q.top() + 34.0), 15.0, tema::ara(ACIK, PARLAMA, h));
    satir_yaz(p, pos2(q.left() + 16.0, q.top() + 74.0), k.ad(), tema::kalin(15.5), YAZI, q.width() - 28.0);
    let alt = match k {
        Komut::Alan => iki("Düğme, resim, pencere boyu", "Buttons, pictures, windows"),
        Komut::Cizgi => iki("İki nokta arası ve açı", "Distance and angle"),
        Komut::Renk => iki("Kodu hemen kopyalanır", "Its code is copied at once"),
        Komut::Cetvel if acik => iki("Ekranda, gizlemek için tıkla", "On screen, click to hide"),
        Komut::Cetvel => iki("Hep üstte duran cetvel", "Stays on top of everything"),
    };
    // Uzun açıklama kesilmesin, iki satıra insin.
    let g = p.layout(alt.into(), tema::yazi(12.5), SONUK, q.width() - 28.0);
    p.galley(pos2(q.left() + 16.0, q.top() + 86.0), g, SONUK);
    r.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// Sayı değeri taşıyan ince ayar çubuğu: sürükle, tıkla ya da ok tuşlarını kullan.
fn kaydirac(ui: &mut Ui, v: &mut f32, (alt, ust): (f32, f32), en: f32, ad: &str) -> Response {
    let (q, mut r) = ui.allocate_exact_size(vec2(en, 34.0), Sense::click_and_drag());
    let iz = Rect::from_min_max(pos2(q.left() + 10.0, q.center().y - 3.0), pos2(q.right() - 10.0, q.center().y + 3.0));
    let once = *v;
    if let Some(p) = r.interact_pointer_pos() {
        if r.dragged() || r.clicked() {
            *v = alt + ((p.x - iz.left()) / iz.width()).clamp(0.0, 1.0) * (ust - alt);
            r.request_focus();
        }
    }
    if r.has_focus() {
        // Oklar bu çubukta kalsın, başka düğmeye atlamasın.
        ui.memory_mut(|m| {
            m.set_focus_lock_filter(r.id, egui::EventFilter { horizontal_arrows: true, ..Default::default() });
        });
        let (sol, sag) = ui.input(|i| (i.key_pressed(Key::ArrowLeft), i.key_pressed(Key::ArrowRight)));
        let adim = (ust - alt) / 400.0;
        *v = (*v + if sag { adim } else { 0.0 } - if sol { adim } else { 0.0 }).clamp(alt, ust);
    }
    if *v != once {
        r.mark_changed();
    }
    r.widget_info(|| egui::WidgetInfo::slider(ui.is_enabled(), *v as f64, ad));
    let h = tema::yumusak(ui.ctx().animate_bool_with_time(r.id.with("u"), r.hovered() || r.has_focus() || r.dragged(), 0.2));
    let o = ((*v - alt) / (ust - alt)).clamp(0.0, 1.0);
    let p = ui.painter();
    p.rect_filled(iz, 3.0, KOYU);
    let x = iz.left() + iz.width() * o;
    p.rect_filled(Rect::from_min_max(iz.min, pos2(x, iz.bottom())), 3.0, tema::ara(BAKIR, ACIK, o));
    p.circle_filled(pos2(x, iz.center().y), 7.5 + 1.5 * h, tema::ara(PARLAMA, Color32::WHITE, h));
    if r.has_focus() {
        p.rect_stroke(q.expand(1.0), 8.0, Stroke::new(1.5_f32, PARLAMA));
    }
    r.on_hover_cursor(egui::CursorIcon::PointingHand)
}

fn baslik_satiri(ui: &mut Ui, ad: &str, sag: impl FnOnce(&mut Ui)) {
    ui.horizontal(|ui| {
        ui.set_height(38.0);
        ui.label(egui::RichText::new(ad).font(tema::kalin(24.0)));
        ui.with_layout(Layout::right_to_left(Align::Center), sag);
    });
}

fn cip(ui: &mut Ui, ad: &str, secili: bool, en: f32) -> Response {
    let (q, r) = ui.allocate_exact_size(vec2(en, 30.0), Sense::click());
    r.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::RadioButton, true, secili, ad));
    let h = tema::yumusak(ui.ctx().animate_bool_with_time(r.id.with("u"), r.hovered() || r.has_focus(), 0.2));
    let s = tema::yumusak(ui.ctx().animate_bool_with_time(r.id.with("s"), secili, 0.25));
    ui.painter().rect_filled(q, 9.0, tema::ara(KOYU.gamma_multiply(h * 0.8), BAKIR, s));
    let c = tema::ara(tema::ara(SONUK, PARLAMA, h), Color32::WHITE, s);
    ui.painter().text(q.center(), Align2::CENTER_CENTER, ad, tema::kalin(13.5), c);
    r.on_hover_cursor(egui::CursorIcon::PointingHand)
}

fn bolum(ui: &mut Ui, ad: &str, ic: impl FnOnce(&mut Ui)) {
    tema::kart().show(ui, |ui| {
        ui.set_width(ui.available_width() - 8.0);
        ui.spacing_mut().item_spacing.y = 10.0;
        ui.label(egui::RichText::new(ad).font(tema::kalin(15.0)).color(ACIK));
        ic(ui);
    });
}

fn satir(ui: &mut Ui, ad: &str, aciklama: &str, sag: impl FnOnce(&mut Ui)) {
    let (q, _) = ui.allocate_exact_size(vec2(ui.available_width(), 38.0), Sense::hover());
    let p = ui.painter();
    let sag_en = 216.0;
    satir_yaz(p, q.left_center() - vec2(0.0, 9.0), ad, tema::yazi(15.0), YAZI, q.width() - sag_en);
    satir_yaz(p, q.left_center() + vec2(0.0, 10.0), aciklama, tema::yazi(12.5), SONUK, q.width() - sag_en);
    let mut u = ui.new_child(
        UiBuilder::new()
            .max_rect(Rect::from_min_max(pos2(q.right() - 204.0, q.top()), q.max))
            .id_salt(ad)
            .layout(Layout::right_to_left(Align::Center)),
    );
    sag(&mut u);
}

impl eframe::App for Ekran {
    fn clear_color(&self, _: &egui::Visuals) -> [f32; 4] {
        ZEMIN.to_normalized_gamma_f32()
    }

    fn update(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        let (dt, odakli, kapat, kucuk, simdi) = ctx.input(|i| {
            let v = i.viewport();
            (i.unstable_dt, v.focused.unwrap_or(true), v.close_requested(), v.minimized.unwrap_or(false), i.time)
        });
        let dt_g = dt.min(0.05);
        let ayar = self.c.ayar();
        // Pencere arkadayken küp durur; kimse bakmazken işlemci yorulmasın.
        if !ayar.az_hareket && odakli {
            self.kup_saat += dt.min(0.2);
        }

        if kapat {
            ctx.send_viewport_cmd(ViewportCommand::CancelClose);
            if ayar.tepsi {
                win::gizle(self.tutamac);
                if self.c.tepsi_ilk() {
                    if let Some(t) = self.c.tepsi.get() {
                        t.bildir(
                            iki("Buradayım", "I am still here"),
                            iki("Saatin yanında çalışıyorum, kısayollar açık. Tamamen kapatmak için simgeye sağ tıkla.", "Running next to the clock, shortcuts stay on. Right-click the icon to quit."),
                        );
                    }
                }
                return;
            }
            self.cikisa_basla(ayar.az_hareket);
        }
        if self.c.cikis.swap(false, Ordering::Relaxed) {
            self.cikisa_basla(ayar.az_hareket);
        }
        if kucuk {
            return;
        }
        if self.baslik_en != dil::ingilizce() {
            self.baslik_en = dil::ingilizce();
            ctx.send_viewport_cmd(ViewportCommand::Title(gorunen_ad().into()));
        }
        // Pencere başka ekrana taşınınca gerçek boy ayarı o ekranınki olsun.
        if simdi - self.monitor_saat > 1.0 {
            self.monitor_saat = simdi;
            self.monitor = monitor::pencerenin(self.tutamac);
        }

        let (ac, kap) = (self.acilis, self.kapanis);
        let gor = move |sira: usize| match (kap, ac) {
            (Some(t), _) => 1.0 - tema::yumusak(t / 0.35),
            (_, Some(t)) => tema::acilis_panel(t, sira),
            _ => 1.0,
        };
        let gecis = ac.is_some() || kap.is_some();
        let logo = egui::SidePanel::left("yan")
            .exact_width(YAN_EN)
            .resizable(false)
            .show_separator_line(false)
            .frame(egui::Frame::none().fill(tema::ara(ZEMIN, YAN, gor(0))).inner_margin(Margin::same(14.0)))
            .show(ctx, |ui| self.yan(ui, gor, !gecis))
            .inner;
        self.sayfa_t = if ayar.az_hareket { 1.0 } else { (self.sayfa_t + dt_g / 0.28).min(1.0) };
        let s = tema::yumusak(self.sayfa_t);
        egui::CentralPanel::default()
            .frame(egui::Frame::none().fill(ZEMIN).inner_margin(Margin { left: 24.0, right: 24.0, top: 20.0, bottom: 20.0 }))
            .show(ctx, |ui| {
                let q = ui.max_rect();
                ui.set_opacity(gor(2) * s);
                let mut u = ui.new_child(UiBuilder::new().max_rect(q.translate(vec2(0.0, 12.0 * (1.0 - s)))));
                match self.sayfa {
                    Sayfa::Olc => self.olc_sayfasi(&mut u),
                    Sayfa::Renkler => self.renk_sayfasi(&mut u),
                    Sayfa::Ayarlar => self.ayar_sayfasi(&mut u),
                }
            });
        if gecis {
            let t = kap.or(ac).unwrap_or(0.0);
            let (m, r, duvar, g) = tema::gecis_kup(ctx.screen_rect(), logo, LOGO_YARI, t, kap.is_some());
            let p = ctx.layer_painter(LayerId::new(Order::Foreground, Id::new("gecis")));
            tema::hale(&p, m, r * 2.6, BAKIR.gamma_multiply(0.22 * g * (1.0 - gor(0))));
            tema::kup_ciz(&p, &Kup { merkez: (m.x, m.y), yari: r, saat: self.kup_saat, duvar, parla: 0.0 }, g);
        } else {
            self.mesajlari_goster(ctx);
            self.sorulari_goster(ctx);
        }

        if let Some(t) = &mut self.kapanis {
            *t += dt_g;
            if *t >= tema::KAPANIS {
                self.c.bitir();
            }
        } else if let Some(t) = &mut self.acilis {
            *t += dt_g;
            if *t >= tema::ACILIS {
                self.acilis = None;
            }
        }
        if self.acilis.is_some() || self.kapanis.is_some() || self.sayfa_t < 1.0 {
            ctx.request_repaint();
        } else if !ayar.az_hareket && odakli {
            // Küp akıcı dönsün ama ekran kartı boşuna yorulmasın.
            ctx.request_repaint_after(Duration::from_millis(40));
        }
    }
}
