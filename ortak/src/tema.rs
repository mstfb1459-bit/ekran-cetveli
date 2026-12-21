//! Ortak görünüm: küpten gelen bakır renkler, yazı tipleri, düğmeler,
//! açılış ve kapanış geçişi.

use crate::kup::{self, Kup};
use eframe::egui::{
    self, epaint, pos2, vec2, Align2, Color32, Context, FontData, FontDefinitions, FontFamily, FontId, Id, Margin, Pos2,
    Rect, Response, Rounding, Sense, Stroke, Ui, Vec2, WidgetInfo, WidgetType,
};

pub const ZEMIN: Color32 = Color32::from_rgb(0x14, 0x10, 0x0C);
pub const YAN: Color32 = Color32::from_rgb(0x1A, 0x13, 0x0F);
pub const KART: Color32 = Color32::from_rgb(0x21, 0x18, 0x13);
pub const KART2: Color32 = Color32::from_rgb(0x2C, 0x1F, 0x18);
pub const KENAR: Color32 = Color32::from_rgb(0x40, 0x2A, 0x1E);
pub const YAZI: Color32 = Color32::from_rgb(0xF7, 0xEB, 0xE1);
pub const SONUK: Color32 = Color32::from_rgb(0xB8, 0xA0, 0x90);
pub const BAKIR: Color32 = Color32::from_rgb(0xD9, 0x53, 0x1E);
pub const ACIK: Color32 = Color32::from_rgb(0xF2, 0x8C, 0x38);
pub const PARLAMA: Color32 = Color32::from_rgb(0xFF, 0xD0, 0xA0);
pub const KOYU: Color32 = Color32::from_rgb(0x3A, 0x16, 0x08);

/// Windows'un simge yazı tipindeki işaretler (Segoe MDL2 Assets).
pub mod ikon {
    pub const OYNAT: &str = "\u{E768}";
    pub const DURAKLAT: &str = "\u{E769}";
    pub const SIFIRLA: &str = "\u{E72C}";
    pub const BITIR: &str = "\u{E73E}";
    pub const ATLA: &str = "\u{E893}";
    pub const SAAT: &str = "\u{E916}";
    pub const GRAFIK: &str = "\u{E9D2}";
    pub const AYAR: &str = "\u{E713}";
    pub const SIL: &str = "\u{E74D}";
    pub const EKLE: &str = "\u{E710}";
    pub const EKSI: &str = "\u{E738}";
    pub const SOL: &str = "\u{E76B}";
    pub const SAG: &str = "\u{E76C}";
    pub const IGNE: &str = "\u{E718}";
    pub const KUCULT: &str = "\u{E73F}";
    pub const BUYUT: &str = "\u{E740}";
    pub const KAYDET: &str = "\u{E74E}";
    pub const SES: &str = "\u{E767}";
    pub const KAPAT: &str = "\u{E711}";
}

pub fn renk(r: kup::Renk) -> Color32 {
    Color32::from_rgb(r[0], r[1], r[2])
}

pub fn ara(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let k = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round() as u8;
    Color32::from_rgba_premultiplied(k(a.r(), b.r()), k(a.g(), b.g()), k(a.b(), b.b()), k(a.a(), b.a()))
}

pub fn yumusak(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

pub fn yazi(boy: f32) -> FontId {
    FontId::proportional(boy)
}
pub fn kalin(boy: f32) -> FontId {
    FontId::new(boy, FontFamily::Name("kalin".into()))
}
pub fn ince(boy: f32) -> FontId {
    FontId::new(boy, FontFamily::Name("ince".into()))
}
pub fn simge_yazi(boy: f32) -> FontId {
    FontId::new(boy, FontFamily::Name("simge".into()))
}

/// Yazı tiplerini ve renkleri bir kez kurar.
pub fn kur(ctx: &Context) {
    let mut f = FontDefinitions::default();
    let yedek = f.families.get(&FontFamily::Proportional).cloned().unwrap_or_default();
    let klasor = std::env::var("WINDIR").unwrap_or_else(|_| "C:\\Windows".into()) + "\\Fonts\\";
    let aile = |f: &mut FontDefinitions, aile: FontFamily, dosya: &str| {
        let mut liste = yedek.clone();
        if let Ok(b) = std::fs::read(format!("{klasor}{dosya}")) {
            f.font_data.insert(dosya.into(), FontData::from_owned(b));
            liste.insert(0, dosya.into());
        }
        f.families.insert(aile, liste);
    };
    aile(&mut f, FontFamily::Proportional, "segoeui.ttf");
    aile(&mut f, FontFamily::Name("kalin".into()), "seguisb.ttf");
    aile(&mut f, FontFamily::Name("ince".into()), "segoeuil.ttf");
    aile(&mut f, FontFamily::Name("simge".into()), "segmdl2.ttf");
    ctx.set_fonts(f);

    ctx.set_theme(egui::Theme::Dark);
    ctx.style_mut(|s| {
        let v = &mut s.visuals;
        v.panel_fill = ZEMIN;
        v.window_fill = KART;
        v.extreme_bg_color = Color32::from_rgb(0x15, 0x0E, 0x0A);
        v.override_text_color = Some(YAZI);
        v.selection.bg_fill = BAKIR.gamma_multiply(0.55);
        v.selection.stroke = Stroke::new(1.0_f32, PARLAMA);
        for w in [&mut v.widgets.noninteractive, &mut v.widgets.inactive, &mut v.widgets.hovered, &mut v.widgets.active] {
            w.rounding = Rounding::same(8.0);
            w.bg_stroke = Stroke::new(1.0_f32, KENAR);
        }
        v.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, BAKIR);
        v.widgets.active.bg_stroke = Stroke::new(1.0_f32, ACIK);
        v.text_cursor.stroke = Stroke::new(2.0_f32, ACIK);
        s.interaction.selectable_labels = false;
        s.interaction.tooltip_delay = 0.5;
        s.spacing.item_spacing = vec2(8.0, 8.0);
        s.spacing.scroll = egui::style::ScrollStyle::thin();
        s.animation_time = 0.18;
    });
}

/// Küpü egui ile çizer.
pub fn kup_ciz(p: &egui::Painter, k: &Kup, gorunurluk: f32) {
    if gorunurluk <= 0.0 || k.yari < 1.0 {
        return;
    }
    let mut m = egui::Mesh::default();
    for d in kup::ciz(k) {
        let b = m.vertices.len() as u32;
        for i in 0..4 {
            m.colored_vertex(pos2(d.kose[i].0, d.kose[i].1), renk(d.renk[i]).gamma_multiply(gorunurluk));
        }
        m.add_triangle(b, b + 1, b + 2);
        m.add_triangle(b, b + 2, b + 3);
    }
    p.add(m);
}

/// Yumuşak ışık halesi.
pub fn hale(p: &egui::Painter, c: Pos2, r: f32, renk: Color32) {
    let mut m = egui::Mesh::default();
    m.colored_vertex(c, renk);
    for i in 0..=48 {
        let a = i as f32 / 48.0 * std::f32::consts::TAU;
        m.colored_vertex(c + r * Vec2::angled(a), Color32::TRANSPARENT);
        if i > 0 {
            m.add_triangle(0, i, i + 1);
        }
    }
    p.add(m);
}

/// Koyudan açığa renk geçişli halka yayı. `oran` 0..1, tepeden saat yönünde.
pub fn halka(p: &egui::Painter, c: Pos2, r: f32, kalin: f32, oran: f32) {
    let oran = oran.clamp(0.0, 1.0);
    if oran <= 0.0005 {
        return;
    }
    let n = ((oran * 220.0).ceil() as usize).max(2);
    let mut m = egui::Mesh::default();
    let pus = 1.0;
    for i in 0..=n {
        let t = i as f32 / n as f32 * oran;
        let y = Vec2::angled(t * std::f32::consts::TAU - std::f32::consts::FRAC_PI_2);
        let k = ara(ara(KOYU, BAKIR, (t * 2.2).min(1.0)), ACIK, (t - 0.35) / 0.65);
        for (d, s) in [(-kalin * 0.5 - pus, false), (-kalin * 0.5, true), (kalin * 0.5, true), (kalin * 0.5 + pus, false)] {
            m.colored_vertex(c + y * (r + d), if s { k } else { Color32::TRANSPARENT });
        }
        if i > 0 {
            let b = (i as u32 - 1) * 4;
            for j in 0..3 {
                m.add_triangle(b + j, b + j + 1, b + j + 4);
                m.add_triangle(b + j + 1, b + j + 5, b + j + 4);
            }
        }
    }
    p.add(m);
    // Uçtaki parlak nokta.
    let y = Vec2::angled(oran * std::f32::consts::TAU - std::f32::consts::FRAC_PI_2);
    hale(p, c + y * r, kalin * 2.2, ACIK.gamma_multiply(0.45));
    p.circle_filled(c + y * r, kalin * 0.72, PARLAMA);
}

#[derive(Clone, Copy, PartialEq)]
pub enum Tur {
    /// Dolu turuncu: ekrandaki asıl iş.
    Ana,
    /// Kenarlıklı sakin düğme.
    Yan,
    /// Zeminsiz.
    Sade,
}

fn renkler(tur: Tur, h: f32, bas: f32, secili: bool) -> (Color32, Color32, Color32) {
    let secili = if secili { 1.0 } else { 0.0 };
    match tur {
        Tur::Ana => (ara(ara(BAKIR, ACIK, h), BAKIR, bas * 0.6), Color32::TRANSPARENT, ara(Color32::WHITE, KOYU, h)),
        Tur::Yan => (
            ara(ara(KART2, KOYU, h.max(secili)), BAKIR, (h * 0.35).max(secili * 0.45) + bas * 0.2),
            ara(KENAR, ACIK, h.max(secili) * 0.8),
            ara(YAZI, PARLAMA, h.max(secili)),
        ),
        Tur::Sade => (
            KOYU.gamma_multiply(h.max(secili) * 0.95),
            Color32::TRANSPARENT,
            ara(SONUK, PARLAMA, h.max(secili)),
        ),
    }
}

fn hareket(ui: &Ui, r: &Response) -> (f32, f32) {
    let c = ui.ctx();
    let h = c.animate_bool_with_time(r.id.with("u"), r.enabled() && (r.hovered() || r.has_focus()), 0.22);
    let b = c.animate_bool_with_time(r.id.with("b"), r.is_pointer_button_down_on(), 0.08);
    (yumusak(h), b)
}

fn odak_cercevesi(ui: &Ui, r: &Response, y: f32) {
    if r.has_focus() {
        ui.painter().rect_stroke(r.rect.expand(2.0), y + 2.0, Stroke::new(1.5_f32, PARLAMA));
    }
}

/// Yazılı düğme; `ikon` boş olabilir. `en` 0 ise yazıya göre genişler.
pub fn dugme(ui: &mut Ui, ikon: &str, metin: &str, tur: Tur, boy: f32, en: f32) -> Response {
    let pt = if boy >= 44.0 { 16.0 } else { 14.0 };
    let g = ui.painter().layout_no_wrap(metin.into(), kalin(pt), Color32::PLACEHOLDER);
    let ig = ui.painter().layout_no_wrap(ikon.into(), simge_yazi(pt), Color32::PLACEHOLDER);
    let ara_b = if ikon.is_empty() { 0.0 } else { 9.0 };
    let ic = g.size().x + ig.size().x + ara_b;
    let en = if en > 0.0 { en } else { ic + boy * 0.9 };
    let (_, r) = ui.allocate_exact_size(vec2(en, boy), Sense::click());
    r.widget_info(|| WidgetInfo::labeled(WidgetType::Button, ui.is_enabled(), metin));
    let (h, b) = hareket(ui, &r);
    let (dolgu, kenar, yz) = renkler(tur, h, b, false);
    let kis = if ui.is_enabled() { 1.0 } else { 0.4 };
    let q = r.rect.shrink(b);
    if tur == Tur::Ana && h > 0.0 {
        ui.painter().add(
            epaint::Shadow { offset: vec2(0.0, 3.0), blur: 18.0 * h, spread: 0.0, color: BAKIR.gamma_multiply(0.45 * h) }
                .as_shape(q, Rounding::same(boy * 0.28)),
        );
    }
    ui.painter().rect(q, boy * 0.28, dolgu.gamma_multiply(kis), Stroke::new(1.0_f32, kenar.gamma_multiply(kis)));
    let x = q.center().x - ic * 0.5;
    let yz = yz.gamma_multiply(kis);
    let w = ig.size();
    ui.painter().galley(pos2(x, q.center().y - w.y * 0.5 + 0.5), ig, yz);
    ui.painter().galley(pos2(x + w.x + ara_b, q.center().y - g.size().y * 0.5), g, yz);
    odak_cercevesi(ui, &r, boy * 0.28);
    r.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// Yalnız işaretli düğme; ne yaptığı üstüne gelince yazar.
pub fn ikon_dugme(ui: &mut Ui, ikon: &str, ipucu: &str, tur: Tur, boy: f32, secili: bool) -> Response {
    let (_, r) = ui.allocate_exact_size(vec2(boy, boy), Sense::click());
    r.widget_info(|| WidgetInfo::selected(WidgetType::Button, ui.is_enabled(), secili, ipucu));
    let (h, b) = hareket(ui, &r);
    let (dolgu, kenar, yz) = renkler(tur, h, b, secili);
    let kis = if ui.is_enabled() { 1.0 } else { 0.35 };
    let q = r.rect.shrink(b);
    ui.painter().rect(q, boy * 0.28, dolgu.gamma_multiply(kis), Stroke::new(1.0_f32, kenar.gamma_multiply(kis)));
    ui.painter().text(q.center() + vec2(0.0, 0.5), Align2::CENTER_CENTER, ikon, simge_yazi(boy * 0.42), yz.gamma_multiply(kis));
    odak_cercevesi(ui, &r, boy * 0.28);
    r.on_hover_text(ipucu).on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// Yan menü satırı.
pub fn menu_satiri(ui: &mut Ui, ikon: &str, metin: &str, secili: bool) -> Response {
    let (_, r) = ui.allocate_exact_size(vec2(ui.available_width(), 42.0), Sense::click());
    r.widget_info(|| WidgetInfo::selected(WidgetType::SelectableLabel, true, secili, metin));
    let (h, _) = hareket(ui, &r);
    let s = yumusak(ui.ctx().animate_bool_with_time(r.id.with("s"), secili, 0.28));
    let p = ui.painter();
    let q = r.rect;
    p.rect_filled(q, 11.0, ara(KOYU.gamma_multiply(h * 0.7), KOYU, s));
    p.rect_filled(
        Rect::from_center_size(pos2(q.left() + 2.0, q.center().y), vec2(3.5, 22.0 * s)),
        2.0,
        ACIK.gamma_multiply(s),
    );
    let c = ara(ara(SONUK, PARLAMA, h), PARLAMA, s);
    p.text(pos2(q.left() + 24.0 + 2.0 * h, q.center().y + 0.5), Align2::CENTER_CENTER, ikon, simge_yazi(17.0), c);
    p.text(pos2(q.left() + 46.0 + 2.0 * h, q.center().y), Align2::LEFT_CENTER, metin, kalin(15.0), c);
    odak_cercevesi(ui, &r, 11.0);
    r.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// Aç/kapa anahtarı.
pub fn anahtar(ui: &mut Ui, acik: &mut bool, ad: &str) -> Response {
    let (q, mut r) = ui.allocate_exact_size(vec2(46.0, 26.0), Sense::click());
    if r.clicked() {
        *acik = !*acik;
        r.mark_changed();
    }
    r.widget_info(|| WidgetInfo::selected(WidgetType::Checkbox, ui.is_enabled(), *acik, ad));
    let t = yumusak(ui.ctx().animate_bool_with_time(r.id.with("a"), *acik, 0.2));
    let (h, _) = hareket(ui, &r);
    let p = ui.painter();
    p.rect(q, 13.0, ara(KART2, BAKIR, t), Stroke::new(1.0_f32, ara(KENAR, ACIK, t.max(h))));
    p.circle_filled(pos2(egui::lerp(q.left() + 13.0..=q.right() - 13.0, t), q.center().y), 8.5 + h, ara(SONUK, Color32::WHITE, t));
    odak_cercevesi(ui, &r, 13.0);
    r.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// Eksi, değer, artı.
pub fn sayac(ui: &mut Ui, d: &mut u32, alt: u32, ust: u32, adim: u32, ad: &str, yaz: impl Fn(u32) -> String) -> bool {
    let once = *d;
    // Sağa yaslı satırda da eksi hep solda kalsın.
    ui.allocate_ui_with_layout(vec2(144.0, 30.0), egui::Layout::left_to_right(egui::Align::Center), |ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        // Basılı tutunca hızlanarak devam eder.
        let tut = |ui: &Ui, r: &Response| {
            if r.clicked() {
                return true;
            }
            if !r.is_pointer_button_down_on() {
                return false;
            }
            let basla = ui.input(|i| i.pointer.press_start_time()).unwrap_or(f64::MAX);
            let simdi = ui.input(|i| i.time);
            let id = r.id.with("son");
            let son = ui.data(|x| x.get_temp::<f64>(id)).unwrap_or(0.0);
            ui.ctx().request_repaint_after(std::time::Duration::from_millis(40));
            if simdi - basla > 0.45 && simdi - son > 0.09 {
                ui.data_mut(|x| x.insert_temp(id, simdi));
                return true;
            }
            false
        };
        let r = ui.add_enabled_ui(*d > alt, |ui| ikon_dugme(ui, ikon::EKSI, &crate::ikif!("{ad}: azalt", "{ad}: decrease"), Tur::Yan, 30.0, false)).inner;
        if tut(ui, &r) {
            *d = d.saturating_sub(adim).max(alt);
        }
        let (q, _) = ui.allocate_exact_size(vec2(84.0, 30.0), Sense::hover());
        ui.painter().text(q.center(), Align2::CENTER_CENTER, yaz(*d), kalin(15.0), YAZI);
        let r = ui.add_enabled_ui(*d < ust, |ui| ikon_dugme(ui, ikon::EKLE, &crate::ikif!("{ad}: artır", "{ad}: increase"), Tur::Yan, 30.0, false)).inner;
        if tut(ui, &r) {
            *d = (*d + adim).min(ust);
        }
    });
    *d != once
}

pub fn kart() -> egui::Frame {
    egui::Frame::none().fill(KART).stroke(Stroke::new(1.0_f32, KENAR)).rounding(16.0).inner_margin(Margin::same(16.0))
}

/// Tek satırlık yazı kutusu.
pub fn kutu(ui: &mut Ui, id: Id, metin: &mut String, ornek: &str, en: f32, sinir: usize) -> Response {
    ui.add(
        egui::TextEdit::singleline(metin)
            .id(id)
            .hint_text(egui::RichText::new(ornek).color(SONUK.gamma_multiply(0.7)))
            .desired_width(en - 24.0)
            .char_limit(sinir)
            .margin(Margin::symmetric(12.0, 8.0))
            .font(yazi(14.5)),
    )
}

/// Ekranı karartıp soru soran pencere. `Some(true)` onay, `Some(false)` vazgeç.
pub fn onay(ctx: &Context, baslik: &str, metin: &str, evet: &str) -> Option<bool> {
    let t = yumusak(ctx.animate_bool_with_time(Id::new(("onay", baslik)), true, 0.18));
    let ekran = ctx.screen_rect();
    let mut sonuc = None;
    egui::Area::new(Id::new("onay_perde")).order(egui::Order::Foreground).fixed_pos(ekran.min).show(ctx, |ui| {
        // Perde altındaki düğmelere basılmasın diye tıklamayı yutar.
        ui.allocate_rect(ekran, Sense::click_and_drag());
        ui.painter().rect_filled(ekran, 0.0, Color32::from_black_alpha((170.0 * t) as u8));
    });
    egui::Area::new(Id::new("onay_kutu"))
        .order(egui::Order::Tooltip)
        .anchor(Align2::CENTER_CENTER, vec2(0.0, 14.0 * (1.0 - t)))
        .show(ctx, |ui| {
            ui.set_opacity(t);
            kart().fill(KART2).inner_margin(Margin::same(24.0)).show(ui, |ui| {
                ui.set_width(360.0);
                ui.label(egui::RichText::new(baslik).font(kalin(19.0)));
                ui.add_space(4.0);
                ui.label(egui::RichText::new(metin).font(yazi(14.5)).color(SONUK));
                ui.add_space(14.0);
                ui.horizontal(|ui| {
                    if dugme(ui, "", evet, Tur::Ana, 38.0, 176.0).clicked() {
                        sonuc = Some(true);
                    }
                    if dugme(ui, "", crate::dil::iki("Vazgeç", "Cancel"), Tur::Yan, 38.0, 176.0).clicked() {
                        sonuc = Some(false);
                    }
                });
            });
        });
    if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
        sonuc = Some(false);
    }
    sonuc
}

/// Açılış: küp ortada kurulur, sonra logosunun yerine uçar.
pub const ACILIS: f32 = 1.75;
/// Kapanış: küp logodan ortaya gelip küçülerek kaybolur.
pub const KAPANIS: f32 = 0.85;

/// Açılışta sıradaki panelin görünürlüğü (0..1).
pub fn acilis_panel(t: f32, sira: usize) -> f32 {
    yumusak((t - 1.05 - sira as f32 * 0.10) / 0.45)
}

/// Açılış/kapanış küpünün yeri, boyu, duvarı ve görünürlüğü.
pub fn gecis_kup(ekran: Rect, logo: Pos2, logo_yari: f32, t: f32, kapanis: bool) -> (Pos2, f32, f32, f32) {
    let orta = ekran.center();
    let buyuk = (ekran.height() * 0.13).clamp(44.0, 95.0);
    if kapanis {
        let u = yumusak(t / 0.45);
        let k = yumusak((t - 0.42) / 0.40);
        (logo + (orta - logo) * u, (logo_yari + (buyuk - logo_yari) * u) * (1.0 - k), 1.0 - k, 1.0 - k * k)
    } else {
        let g = 1.0 - (1.0 - (t / 0.55).clamp(0.0, 1.0)).powi(3);
        let u = yumusak((t - 0.95) / 0.70);
        (
            orta + (logo - orta) * u,
            (buyuk + (logo_yari - buyuk) * u) * g,
            yumusak((t - 0.25) / 0.55),
            yumusak(t / 0.3),
        )
    }
}
