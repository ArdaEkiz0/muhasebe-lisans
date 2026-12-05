# muhasebe-lisans

Muhasebe Paketi ekosisteminin **lisans dogrulama cekirdegi** (Rust). Muhasebe
Paketi'nin Python hattindaki (`lisans.py`, `lisans_cekirdek.py`,
`rust/lisans_hizli`) bilet ve anahtar kurallarinin Rust karsiligidir; native
Rust urunleri (Finansal Hesaplayici, Ofis Kasasi) kapilarini buna dayandirir.

Baglayici sozlesme (dosya yollari, HWID tarifleri, bilet/anahtar formatlari,
degismezler): Muhasebe Paketi'nin **ozel kaynak deposundaki
`docs/LISANS_SOZLESMESI.md`**. Bu dokuman herkese acik degildir. Kod ile o
dokuman cakisirsa once testlere bak.

## Guncel lisans modeli (v2, 25 Kas 2026'dan beri)

- **15 gunluk deneme kalkti.** Anahtarsiz kullanim yok: imzali bilet yoksa
  urun kilitlidir ve kullanicidan urun anahtari istenir.
- Musteri `MP-XXXX-XXXX-XXXX` urun anahtarini uygulamada ya da
  <https://muhasebepaketi.com.tr/lisans> portalinda etkinlestirir. Urun
  anahtari tek basina yetki degildir; cihaz yetkisi sunucunun imzaladigi
  bilettir.
- Sunucu: **worker_v2** (Cloudflare Worker + D1),
  `https://lisans.muhasebepaketi.com.tr`. Istemci uclari
  `POST /api/v2/activate`, `/api/v2/durum`, `/api/v2/cikar`; yonetim uclari
  `/api/v2/admin/*`. Eski `*.workers.dev` / `/api/register` (v1) sunucusu
  yalnizca eski surumlere hizmet verir.
- Bilet govdesi: `{hwid, until, iat, modul, key, tip, min_surum, donem_sonu}`.
  `modul` urunu gosterir (`kdv|mizan|sgk|kasa|radar|paket`); istemci kurali
  `modul == kendi urunu` **veya** `modul == "paket"`. `modul` alani olmayan
  eski (v1) bilet yalnizca KDV sayilir. Gizli imza anahtari yalnizca
  worker'in secret'indadir.
- Uygulama surumleri `ArdaEkiz0/muhasebe-paketi` deposundan ve
  <https://muhasebepaketi.com.tr> sitesinden dagitilir.

## Ne yapar

- `bilet::bilet_dogrula`: sunucunun Ed25519 imzali
  `b64url(govde_json).b64url(imza)` biletini dogrular, govdeyi cozumler.
  Imzalanan yuk govde JSON'unun ham UTF-8 baytlaridir. Uretim:
  worker_v2 `biletImzala` (v1: `worker/index.js` `yetkiImzala`); tuketim:
  `lisans.py` `_bilet_dogrula`. Bilinmeyen govde alanlari yok sayilir.
- `anahtar::imzali_anahtar_dogrula`: **eski (v1)** imzali satis anahtari
  `ONEK-XXXX-XXXX-XXXX-XXXX.BITIS.LIMIT.imza` dogrulamasi (KDV ve LMZ ayni
  yapi). v2'de bu bicimle yeni satis yapilmaz; `lisans.py` `anahtar_gir`
  yalnizca eski kayitlari okumak icin durur.
- `karar`: bilet/kalan gun/kilit metni kararlari; Python
  `rust/lisans_hizli` (pyo3) eklentisinin aynasi. Tarih aritmetigi
  chrono'suz (Hinnant).
- `kimlik`: cihaz kimligi (`ONEK-` + sha256[-16:] 4'luk grup; paket
  dunyasinda ONEK `KDV`).
- `sabitler`: Python ile paylasilan sabitler ve GOMULU ACIK ANAHTARLAR
  (bunlar zaten her dagitilan ikiliye gomuludur; gizli degildir).

## Python v2 ile uyum (0.2.0)

0.2.0'dan beri crate, Python hattinin v2 davranisini izler (altin vektorler
`rust/lisans_hizli` v2'den uretildi, bkz. `tests/sozlesme.rs`), gomulu acik anahtarlarin gecerliligi.

- `karar::bilet_karari`: `modul == "paket"` bileti **tum modullerin**
  kapisini acar; aksi hâlde birebir modul eslesmesi gerekir; `modul` alani
  olmayan eski (v1) bilet yalnizca KDV sayilir. `Ok(None)` = kilit (denemeye
  dusulmez).
- `karar::kilit_metni`: v2 metinleri. "kilitli" her zaman "Lisans gerekli" +
  urun anahtari yonlendirmesi; "deneme suresi doldu" metni kalkti.
- `bilet::Govde`: v2 alanlarini da verir (`key`, `tip`, `min_surum`,
  `donem_sonu`) ve `paket_mi()` yardimcisi var. `#[non_exhaustive]`: struct
  literal yerine `Govde::default()` kullanin.
- `sabitler::PAKET_MODUL = "paket"` eklendi.
- v1 deneme API'si (`karar::deneme_karari`, `DenemeDurumu`, `DenemeKarari`,
  `kimlik::deneme_anahtari`, `sabitler::DENEME_GUN`, `sabitler::CEVRIMDISI_GUN`)
  silinmedi ama `#[deprecated]`: sozlesme §11 bunlari "yalniz miras kod"
  olarak sayiyor. Yeni kapi bunlari cagirmamali; bileti olmayan kapi
  kilitlidir. Bir sonraki kirici surumde kaldirilabilirler.

Bilinen tek ayrinti: `until` alani bos bilet, `lisans_hizli` v2'de oldugu
gibi suresiz aktif sayilir. worker_v2 bos `until` uretmez; etkinlestirmede
bos `until`'i reddetmek cagiranin isidir.

### 0.1 → 0.2 gecisi

- `kilit_metni("kilitli", "deneme", ..)` artik deneme metni dondurmez.
- `bilet_karari` artik `"paket"` biletini her modul icin kabul eder; cagiran
  bunu kendisi ele aliyorsa o kodu kaldirabilir.
- `Govde { .. }` literal'i derlenmez; `Govde::default()` + alan atamasi.
- Deneme API'si icin derleme uyarisi gelir; v2 kapisinda o dal kaldirilmali.

## Ne yapMAZ

- Imza **uretemez** (gizli anahtar yok ve olmayacak; satici araclari
  repo disinda durur).
- Disk/kayit defteri/ag erisimi yok: girdi alir, karar dondurur. Cagiran
  uygulamaya bagli durumsal kisimlar (sqlite, lease dosyalari, env
  kapilari) crate'in disindadir; sozlesme dokumaninda anlatilir.

## Kullanim

```rust
use muhasebe_lisans::{bilet_dogrula, sabitler};

let govde = bilet_dogrula(&ticket, sabitler::PAKET_YETKI_ACIK_ANAHTARI)?; // Err => yok say
```

## Test

`cargo test`: tarih gidip-gelir, imza kurallari (gecerli/tahrif edilmis),
grace asimi, paket bileti kurallari, altin vektorler (v2: 5 Ara 2026'da
`lisans_hizli` v2 ile; v1 deneme: 21 Kas 2026'da canli `.pyd` ile uretildi,
bkz. `tests/sozlesme.rs`), gomulu acik anahtarlarin gecerliligi.
