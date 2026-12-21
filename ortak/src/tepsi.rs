//! Saatin yanındaki simge, sağ tık menüsü ve Windows bildirimi.
//! Kendi iş parçacığında çalışır; ana pencere gizliyken de yanıt verir.

use crate::win::genis;
use std::cell::RefCell;
use std::ptr::{null, null_mut};
use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, WPARAM};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::Shell::*;
use windows_sys::Win32::UI::WindowsAndMessaging::*;

const WM_SIMGE: u32 = WM_APP + 1;
pub const WM_ONE_GEL: u32 = WM_APP + 2;
const WM_IPUCU: u32 = WM_APP + 3;
const WM_BILDIR: u32 = WM_APP + 4;
const WM_KAPAT: u32 = WM_APP + 5;

pub fn sinif(ad: &str) -> String {
    format!("CorseusTepsi.{ad}")
}

pub enum Olay {
    /// Simgeye tıklandı, bildirime tıklandı ya da program yeniden açıldı.
    OneGel,
    Menu(u32),
}

pub type Menu = Box<dyn Fn() -> Vec<(u32, String)> + Send>;
pub type Dinle = Box<dyn Fn(Olay) + Send>;

struct Ic {
    ad: String,
    ipucu: String,
    menu: Menu,
    dinle: Dinle,
    gorev_cubugu: u32,
}

thread_local! {
    static IC: RefCell<Option<Ic>> = const { RefCell::new(None) };
}

#[derive(Clone, Copy)]
pub struct Tepsi(isize);

impl Tepsi {
    pub fn kur(ad: &str, ipucu: &str, menu: Menu, dinle: Dinle) -> Tepsi {
        let (g, a) = std::sync::mpsc::channel();
        let (ad, ipucu) = (ad.to_string(), ipucu.to_string());
        let kuruldu = std::thread::Builder::new().name("tepsi".into()).spawn(move || unsafe {
            let ornek = GetModuleHandleW(null());
            let s = genis(&sinif(&ad));
            let mut c: WNDCLASSW = std::mem::zeroed();
            c.lpfnWndProc = Some(islem);
            c.hInstance = ornek;
            c.lpszClassName = s.as_ptr();
            RegisterClassW(&c);
            let h = CreateWindowExW(0, s.as_ptr(), s.as_ptr(), 0, 0, 0, 0, 0, null_mut(), null_mut(), ornek, null());
            let _ = g.send(h as isize);
            if h.is_null() {
                return;
            }
            let gc = RegisterWindowMessageW(genis("TaskbarCreated").as_ptr());
            IC.with(|i| *i.borrow_mut() = Some(Ic { ad, ipucu, menu, dinle, gorev_cubugu: gc }));
            simge(h, NIM_ADD, None);
            let mut m: MSG = std::mem::zeroed();
            while GetMessageW(&mut m, null_mut(), 0, 0) > 0 {
                TranslateMessage(&m);
                DispatchMessageW(&m);
            }
        });
        Tepsi(kuruldu.ok().and_then(|_| a.recv().ok()).unwrap_or(0))
    }

    fn yolla(&self, msj: u32, veri: Option<Box<(String, String)>>) {
        if self.0 == 0 {
            return;
        }
        let p = veri.map_or(0, |b| Box::into_raw(b) as isize);
        unsafe {
            if PostMessageW(self.0 as HWND, msj, 0, p) == 0 && p != 0 {
                drop(Box::from_raw(p as *mut (String, String)));
            }
        }
    }

    pub fn ipucu(&self, metin: &str) {
        self.yolla(WM_IPUCU, Some(Box::new((metin.into(), String::new()))));
    }

    pub fn bildir(&self, baslik: &str, metin: &str) {
        self.yolla(WM_BILDIR, Some(Box::new((baslik.into(), metin.into()))));
    }

    /// Simgeyi hemen kaldırır (kapanışta saatin yanında ölü simge kalmasın).
    pub fn kaldir(&self) {
        if self.0 != 0 {
            unsafe {
                SendMessageTimeoutW(self.0 as HWND, WM_KAPAT, 0, 0, SMTO_ABORTIFHUNG, 500, null_mut());
            }
        }
    }
}

fn yaz(hedef: &mut [u16], s: &str) {
    let son = hedef.len() - 1;
    let mut i = 0;
    for c in s.chars() {
        let mut b = [0u16; 2];
        let p = c.encode_utf16(&mut b);
        if i + p.len() > son {
            break;
        }
        hedef[i..i + p.len()].copy_from_slice(p);
        i += p.len();
    }
    hedef[i] = 0;
}

unsafe fn simge(h: HWND, is: u32, bildirim: Option<(&str, &str)>) {
    let mut n: NOTIFYICONDATAW = std::mem::zeroed();
    n.cbSize = std::mem::size_of::<NOTIFYICONDATAW>() as u32;
    n.hWnd = h;
    n.uID = 1;
    n.uFlags = NIF_ICON | NIF_MESSAGE | NIF_TIP;
    n.uCallbackMessage = WM_SIMGE;
    let (g, y) = (GetSystemMetrics(SM_CXSMICON), GetSystemMetrics(SM_CYSMICON));
    let ornek = GetModuleHandleW(null());
    // 1 numaralı kaynak: derlemede gömülen küp simgesi.
    n.hIcon = LoadImageW(ornek, 1 as *const u16, IMAGE_ICON, g, y, LR_SHARED) as HICON;
    IC.with(|i| {
        if let Some(ic) = i.borrow().as_ref() {
            yaz(&mut n.szTip, &ic.ipucu);
        }
    });
    if let Some((b, m)) = bildirim {
        n.uFlags |= NIF_INFO;
        yaz(&mut n.szInfoTitle, b);
        yaz(&mut n.szInfo, m);
        // Sesi uygulama kendi çalar; büyük simge küp olsun.
        n.dwInfoFlags = NIIF_USER | NIIF_LARGE_ICON | NIIF_NOSOUND;
        n.hBalloonIcon = LoadImageW(
            ornek,
            1 as *const u16,
            IMAGE_ICON,
            GetSystemMetrics(SM_CXICON),
            GetSystemMetrics(SM_CYICON),
            LR_SHARED,
        ) as HICON;
    }
    Shell_NotifyIconW(is, &n);
}

fn haber(o: Olay) {
    IC.with(|i| {
        if let Some(ic) = i.borrow().as_ref() {
            (ic.dinle)(o);
        }
    });
}

unsafe fn menu_ac(h: HWND) {
    let liste = IC.with(|i| i.borrow().as_ref().map(|ic| (ic.menu)())).unwrap_or_default();
    let m = CreatePopupMenu();
    for (no, ad) in &liste {
        if *no == 0 {
            AppendMenuW(m, MF_SEPARATOR, 0, null());
        } else {
            AppendMenuW(m, MF_STRING, *no as usize, genis(ad).as_ptr());
        }
    }
    let mut p = POINT { x: 0, y: 0 };
    GetCursorPos(&mut p);
    // Menü dışına tıklanınca kapansın diye pencere öne alınır.
    SetForegroundWindow(h);
    let secim = TrackPopupMenu(m, TPM_RETURNCMD | TPM_NONOTIFY | TPM_RIGHTBUTTON, p.x, p.y, 0, h, null());
    DestroyMenu(m);
    if secim > 0 {
        haber(Olay::Menu(secim as u32));
    }
}

unsafe extern "system" fn islem(h: HWND, msj: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    match msj {
        WM_SIMGE => {
            match l as u32 {
                WM_LBUTTONUP | NIN_BALLOONUSERCLICK => haber(Olay::OneGel),
                WM_RBUTTONUP => menu_ac(h),
                _ => {}
            }
            0
        }
        WM_ONE_GEL => {
            haber(Olay::OneGel);
            0
        }
        WM_IPUCU | WM_BILDIR if l != 0 => {
            let b = Box::from_raw(l as *mut (String, String));
            if msj == WM_IPUCU {
                IC.with(|i| {
                    if let Some(ic) = i.borrow_mut().as_mut() {
                        ic.ipucu = b.0;
                    }
                });
                simge(h, NIM_MODIFY, None);
            } else {
                simge(h, NIM_MODIFY, Some((&b.0, &b.1)));
            }
            0
        }
        WM_KAPAT => {
            simge(h, NIM_DELETE, None);
            0
        }
        _ => {
            let yeniden = IC.with(|i| {
                i.try_borrow().is_ok_and(|i| i.as_ref().is_some_and(|ic| ic.gorev_cubugu == msj && !ic.ad.is_empty()))
            });
            if yeniden {
                // Görev çubuğu yeniden başladı: simgeyi geri koy.
                simge(h, NIM_ADD, None);
            }
            DefWindowProcW(h, msj, w, l)
        }
    }
}