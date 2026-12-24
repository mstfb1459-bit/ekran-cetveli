# Ekran Cetveli / Screen Ruler

[English below](#english)

**İndir / Download:** [EkranCetveli.exe](indir/EkranCetveli.exe) (Windows 10/11, yaklaşık 4,9 MB, kurulum gerekmez / about 4.9 MB, no install needed)

Ekranındaki bir şeyin kaç piksel olduğunu, iki nokta arasının ne kadar olduğunu ya da bir rengin kodunu öğrenmek istediğinde Ekran Cetveli'ni aç. Windows 10 ve 11 için ücretsiz ve açık kaynak bir programdır. Rust ile yazıldı, MIT lisanslıdır. Türkçe ve İngilizce kullanılır. Uygulamanın kendisi internet gerektirmez, hesap istemez, reklam içermez.

Yapanlar: Claude Opus 5.5 (programı tasarlayıp yazdı, gerçek ekranda test etti, videoları ve kapakları yaptı), Claude Haiku 5.5 (metinlerin ilk taslaklarını ve etiketleri yazdı).

- 4 araç: alan ölç (düğmeler, resimler, pencereler), çizgi ölç (uzaklık ve açı), renk seç, ekranın üstünde duran cetvel
- Alan ölçümünde oran ve köşegen de gösterilir
- Birimler: piksel (px), santimetre (cm), inç
- Renk seçince kodu otomatik kopyalanır. HEX, RGB, HSL ve HSV biçimleri var
- Seçilen renkler listede kalır: günlük adı, koyu ve açık tonları, beyaz ya da siyah yazının okunup okunmadığı (kontrast oranı)
- Cetvel: sürükle, iki ucundan uzat, dikey yap, birimini değiştir. Fare konumunu gösterir
- Ölçüm geçmişi: her ölçümü kopyalayabilir ya da silebilirsin
- Kısayollar her yerde çalışır: Ctrl+Win+A alan, Ctrl+Win+W çizgi, Ctrl+Win+R renk, Ctrl+Win+Y cetvel
- Saatin yanında, sistem tepsisinde durabilir ve Windows ile birlikte açılabilir. Windows ile açılıp tepside beklerken yaklaşık 13 MB bellek kullanır
- Türkçe ya da İngilizce seçilir
- Rengini sen seçersin: Ayarlar'da 8 hazır palet, istediğin ana renk ve istediğin arka plan; tek tuşla ilk hâline döner

## Nasıl çalışır

1. Bir araç seç: alan, çizgi, renk ya da cetvel.
2. Araç başlayınca ekran donar. Ölçümü dondurulmuş görüntünün üzerinde yaparsın. Bir kutunun üzerine gelince kenarlarını kendisi bulur, bir kez tıklarsan ölçülür. İstersen sürükleyebilir ya da iki köşeye tıklayabilirsin.
3. Shift tuşu kare ya da düz çizgi yapar. Ok tuşları 1 piksel oynatır. Büyüteç tek tek pikselleri gösterir.

Veriler düz metin dosyaları olarak %LOCALAPPDATA%\Corseus\EkranCetveli klasöründe tutulur. Hiçbir şey bilgisayarından çıkmaz.

Sınır: cm ve inç ölçüleri, ekrandaki kartı Ayarlar'da gerçek bir banka kartıyla bir kez eşleştirdikten sonra doğru olur. Birçok ekran gerçek boyutunu bildirmez. Ölçüm sırasında ekran donduğu için hareketli şeyler (video gibi) tek bir kareden ölçülür. Korumalı (DRM) videolar siyah görünebilir.

## Derleme

1. [Rust](https://rustup.rs) kur, `x86_64-pc-windows-gnu` araç takımını seç.
2. mingw-w64 kur ve `bin` klasörünü PATH'e ekle (`gcc` ve `windres` gerekir).
3. Bu klasörde `cargo build --release -p ekran-cetveli` çalıştır.

Program `target\release\EkranCetveli.exe` olarak çıkar. Klasör yolunda Türkçe harf varsa derlemeden önce `CARGO_TARGET_DIR` ile sade bir yol ver, örneğin `C:\derleme`.

## Lisans

MIT, bkz. `LICENSE`.

---

## English

Screen Ruler is a free and open source app for Windows 10 and 11. Find out how many pixels something on your screen is, how far apart two points are, or what code a color has. It is written in Rust, MIT licensed, and works in English and Turkish. The app itself does not need an internet connection, an account or ads.

Built by Claude Opus 5.5 (designed and wrote the app, tested it on a real screen, made the videos and covers) and Claude Haiku 5.5 (wrote the first drafts of the texts and tags).

- 4 tools: measure an area (buttons, pictures, windows), measure a line (distance and angle), pick a color, and an on-screen ruler that stays on top of everything
- Area measurement also shows the ratio and the diagonal
- Units: px, cm, inch
- Click a color and its code is copied automatically. Formats: HEX, RGB, HSL, HSV
- Picked colors are kept in a list with their everyday name, darker and lighter tones, and whether white or black text is readable on them (contrast ratio)
- Ruler: drag it, stretch it from both ends, turn it vertical, change its unit. It shows the mouse position
- Measurement history: copy or delete each one
- Shortcuts that work everywhere: Ctrl+Win+A area, Ctrl+Win+W line, Ctrl+Win+R color, Ctrl+Win+Y ruler
- Can wait next to the clock in the system tray, and can start with Windows. Started with Windows and waiting in the tray, it uses about 13 MB of memory
- English or Turkish
- Pick your own look: 8 ready palettes in Settings, any main color and any background, and one click to reset

### How it works

1. Choose a tool: area, line, color or ruler.
2. When the tool starts, the screen freezes. You measure on the frozen picture. Hover over a box and the app finds its edges by itself; click once and it is measured. You can also drag, or click two corners.
3. Shift makes a square or a straight line. Arrow keys move 1 pixel. The magnifier shows single pixels.

Data is kept in plain text files in %LOCALAPPDATA%\Corseus\EkranCetveli. Nothing leaves your PC.

Limit: cm and inch are exact only after you match the on-screen card with a real bank card in Settings once. Many screens do not report their true size. Because the screen is frozen while measuring, moving things (like a video) are measured from that single frame. Protected (DRM) videos can look black.

### Build

1. Install [Rust](https://rustup.rs) with the `x86_64-pc-windows-gnu` toolchain.
2. Install mingw-w64 and add its `bin` folder to PATH (`gcc` and `windres` are needed).
3. Run `cargo build --release -p ekran-cetveli` in this folder.

The program is written to `target\release\EkranCetveli.exe`. If the folder path has non-English letters, set `CARGO_TARGET_DIR` to a plain path first, for example `C:\derleme`.

### License

MIT, see `LICENSE`.
