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

## Bilinen farklar (crate henuz v2'ye guncellenmedi)

Crate'in kodu 21 Kas 2026'daki v1 sozlesmesine gore yazildi. Python hattiyla
su farklar var; kod degisikligi ayri bir is olarak bekliyor:

- `karar::bilet_karari`, `modul: "paket"` biletini diger modulleri acan
  bilet olarak **kabul etmez**; yalnizca birebir modul eslesmesine bakar.
  `lisans_hizli` v2'de `"paket"` tum modulleri acar. Bir native urun v2
  paket biletini okuyacaksa cagiran bunu simdilik kendisi ele almalidir.
- `karar::deneme_karari`, `kimlik::deneme_anahtari`, `DenemeDurumu`,
  `sabitler::DENEME_GUN` ve `sabitler::CEVRIMDISI_GUN` v1 deneme akisindan
  kalmadir. Python hattinda ve worker_v2'de karsiliklari yoktur; altin
  vektor testleri ve API uyumu icin duruyorlar. Yeni kodda kullanmayin.
- `until` alani bos bilet `bilet_karari`'nda suresiz aktif sayilir. v2'de
  sunucu bos `until` uretmez ve istemci etkinlestirmede bos `until`'i
  reddeder; bu kontrol cagirana duser.
- `bilet::Govde` yalnizca `hwid`, `until`, `iat`, `modul` alanlarini verir.
  v2 govdesindeki `key`, `tip`, `min_surum`, `donem_sonu` imza kapsaminda
  dogrulanir ama disari verilmez.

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
grace asimi, altin vektorler (21 Kas 2026'da canli `lisans_hizli.pyd` ile
uretildi, bkz. `tests/sozlesme.rs`), gomulu acik anahtarlarin gecerliligi.
