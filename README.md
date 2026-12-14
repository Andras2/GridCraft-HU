# GridCraft HU – magyar kiadás

**Nyílt forráskódú táblázatkezelő, magyar kezelőfelülettel, magyar képletekkel és területi beállításokkal.**

[Letöltések és kiadások](https://github.com/Andras2/GridCraft-HU/releases) · [Fordítási állapot](https://github.com/Andras2/GridCraft-HU/actions) · [Hibajelentés](https://github.com/Andras2/GridCraft-HU/issues) · [Eredeti projekt](https://github.com/storytold/gridcraft)

> A GridCraft HU az eredeti [GridCraft](https://github.com/storytold/gridcraft) nem hivatalos, önállóan karbantartott magyar kiadása. Nem az ArtCraft csapat hivatalos terjesztése. A magyar változat az eredeti nyílt forráskódra, annak funkcióira és licenceire épül. Elsősorban magyar nyelvű oktatási és intézményi Windows–Lubuntu környezethez készült.

**A kiadás alapja:** GridCraft 0.20.0. A magyar változat kiadásait a `hu-v*` Git-címkék azonosítják. Az alkalmazásban látható eredeti verziószám ettől eltérhet. A ténylegesen letölthető csomagok és aktuális magyar verziók a Releases oldalon találhatók.

## Tartalom

- [A program bemutatása](#a-program-bemutatása)
- [A magyar kiadás újdonságai](#a-magyar-kiadás-újdonságai)
- [Funkciók és fájlformátumok](#funkciók-és-fájlformátumok)
- [Letöltés és telepítés](#letöltés-és-telepítés)
- [Frissítés és intézményi telepítés](#frissítés-és-intézményi-telepítés)
- [Fejlesztőknek és karbantartóknak](#fejlesztőknek-és-karbantartóknak)
- [Fejlesztési állapot és korlátok](#fejlesztési-állapot-és-korlátok)
- [A magyar irodai csomag](#a-magyar-irodai-csomag)
- [Licenc és közreműködők](#licenc-és-közreműködők)

## A program bemutatása

A GridCraft az ArtCraft csapat Rust nyelven fejlesztett táblázatkezelője. A menüszalag, a szerkesztőléc, a munkalapfülek, a cellaformázás és a függvények a megszokott táblázatkezelő munkafolyamatokat követik. A natív fájlformátum az XLSX. A magyar változat célja, hogy magyar nyelvű oktatási és irodai környezetben is könnyen használható legyen.

Az eredeti alkalmazás natív Rust kódbázisra és egui felületre épül, az alapvető dokumentumkezelés helyben történik. Az eredeti projekt más operációs rendszereket és webes futtatást is támogat; a magyar kiadás itt jelenleg csak Windows x64 és Linux amd64 csomagokat biztosít.

![Munkafüzet, táblázat és diagram az eredeti GridCraft felületén](docs/images/hero-sales.png)

*Munkafüzet, táblázat és diagram az eredeti GridCraft felületén.*

![Képletek és függvénykönyvtár](docs/images/grades-formulas.png)

*Képletek és függvénykönyvtár.*

További eredeti képernyőképek: [Kimutatás és mezőlista](docs/images/pivot.png) · [Oldaltörés-előnézet](docs/images/page-break.png).

*A fenti képek az eredeti forráskód dokumentációjából származnak. Nem a magyar felület tesztképei.*

## A magyar kiadás újdonságai

- Magyar kezelőfelület, menüpontok, párbeszédablakok, állapotjelzések és eszköztippek.
- Magyar Excel-függvénynevekhez igazított képletbevitel, függvénykereső és magyar függvénysúgó. A változatlan magyar/angol nevű függvények megtartják a nevüket.
- Magyar területi formátum: tizedesvessző, pontosvesszős függvényargumentumok, szóközös ezres tagolás, forint és magyar dátumformátumok.
- Magyar szám- és dátumbevitel, CSV-kezelés, vágólap és képletbeillesztés javításai; magyar rendezési szabályok.
- Új munkafüzetekhez választható Times New Roman és 12 pontos betűméret; magyar területi beállításnál A4-es papírméret.
- Magyar Hunspell-alapú helyesírás-ellenőrzés, megfelelően telepített külső motorral és szótárral.

A magyar képletbevitel nem változtatja meg az XLSX szabványos belső képletszintaxisát. A fájlok mentésekor a szabványos függvénynevek használata segíti a más táblázatkezelőkkel való együttműködést. A támogatott függvények köre nem azonos a Microsoft Excel teljes függvénykészletével.

Példák magyar felületen:

```text
=SZUM(A1:A10)
=ÁTLAG(B2:B20)
=HA(A1>0;"Igen";"Nem")
```

A nyelvi és területi beállításokat a program beállításaiban, illetve a munkafüzethez tartozó beállításokban lehet ellenőrizni.

## Funkciók és fájlformátumok

Az alábbiak az eredeti alkalmazás dokumentált képességei. A magyarítás nem jelent új motorimplementációt és nem garantálja valamennyi funkció teljes kompatibilitását.

| Terület | Funkciók |
|---|---|
| Munkafüzetek | Munkalapok, cellák, tartományok, névvel ellátott tartományok, szerkesztőléc, automatikus kitöltés |
| Képletek | Több mint 500 nyilvántartott függvény, dinamikus tömbök, LET, LAMBDA, strukturált hivatkozások, függőségi gráf alapú újraszámítás |
| Formázás | Cellastílusok, számformátumok, feltételes formázás, színskálák, adatsávok, pénznemek |
| Adatkezelés | Rendezés, automatikus szűrő, adatérvényesítés, villámkitöltés, csoportosítás és részösszegek |
| Kimutatások | Mezőlista, szűrők, elrendezések, dátumcsoportosítás és összesítések |
| Diagramok | Oszlop-, vonal- és további diagramok, diagramtervezés és formázó ablaktábla, értékgörbék |
| Objektumok | Képek, alakzatok, hivatkozások és megjegyzések; cellákba helyezhető statikus képek |
| Nyomtatás | Oldaltörés-előnézet, nyomtatási beállítások, PDF-export |

### Fájlformátumok

- **XLSX:** megnyitás és mentés; a stílusok, képletek, táblázatok, diagramok és számos egyéb munkafüzet-elem kezelése.
- **CSV, TSV:** elválasztójelekkel tagolt adatok kezelése.
- **XLS (Excel 97–2003):** importálás értékekkel, képletekkel és számformátumokkal; az eredeti objektumok és teljes formázás megőrzése korlátozott.
- **XLSB, ODS:** munkalapadatok importálása a fájlban tárolt értékek alapján, nem teljes értékű oda-vissza szerkesztés.

### Működés és teljesítmény

A számítási motor függőségi gráfot és növekményes újraszámítást használ. A virtualizált rács elsősorban a látható cellákat jeleníti meg; a visszavonáshoz használt munkafüzet-pillanatképek megosztott adatszerkezeteken alapulnak. Az eredeti program natív egui felületet használ, nem Electron-alapú. Az XLSX-hűség és a nagyon nagy munkafüzetek teljesítménye továbbra is fejlesztési terület.

## Letöltés és telepítés

A magyar telepítőket kizárólag a [GridCraft HU Releases](https://github.com/Andras2/GridCraft-HU/releases) oldalról töltsük le. Privát tároló esetén GitHub-bejelentkezés és hozzáférési jogosultság szükséges. A `0.x` kiadások előzetes kiadások lehetnek; nem feltétlenül jelennek meg a GitHub „Latest” jelölésével. Mindig ellenőrizzük a megfelelő `hu-v*` címkét és a letölthető fájlokat.

| Rendszer | Formátum | Használat |
|---|---|---|
| Windows x64 | `.msi` | Rendszerre telepíthető csomag |
| Windows x64 | `.zip` | Kicsomagolható, hordozható változat |
| Linux amd64 (x86_64) | `.deb` | Natív Debian/Ubuntu/Lubuntu telepítés |
| Linux amd64 (x86_64) | `.tar.gz` | Kicsomagolható Linux-változat |

A csomagok csak a sikeres fordítás után jelennek meg. A fájlnév tartalmazhat HU címkét, eredeti verziót vagy forráscommit-azonosítót is. A Windows MSI nincs digitálisan aláírva; a Windows biztonsági figyelmeztetést jeleníthet meg. A telepítés előtt ellenőrizzük a forrást és az ellenőrzőösszeget.

### Windows

Töltsük le az MSI-t, majd indítsuk a Windows telepítőt. Korlátozott intézményi fiók helyett rendszergazda végezze a telepítést. A ZIP-változatnál csomagoljuk ki az összes fájlt egy külön könyvtárba, és onnan indítsuk az alkalmazást.

### Lubuntu, Ubuntu, Debian

Töltsük le a DEB-fájlt, majd a letöltés helyén rendszergazdai jogosultsággal telepítsük:

```bash
sudo apt install ./LETOLTOTT_CSOMAG.deb
```

A `LETOLTOTT_CSOMAG.deb` helyére a tényleges fájlnév kerül. A csomag a normál rendszeralkalmazások közé kerül, így a tanári profilból is elindítható. A tanári fióknak nem kell terminál- vagy telepítési jogosultság. A csomagok a kiadási workflow Ubuntu 22.04-es környezetében készülnek; a pontos disztribúció- és függőségi kompatibilitást a célgépen ellenőrizni kell.

### Magyar helyesírás és betűkészletek Lubuntun

A magyar helyesírás-ellenőrzéshez telepítsük a Hunspell motort és a magyar szótárat:

```bash
sudo apt install hunspell hunspell-hu
```

A Times New Roman nem része a GridCraft csomagjának. A rendszerben jogszerűen telepített betűkészletet használja. Ha nincs telepítve, a rendszer másik betűtípust helyettesíthet be.

### Ellenőrzőösszegek

A kiadáshoz tartozó platformonkénti `SHA256SUMS-*.txt` fájlok segítségével ellenőrizhetők a csomagok. Az összes hivatkozott fájlt ugyanabba a mappába töltsük le; Linuxon például:

```bash
sha256sum -c SHA256SUMS-linux.txt
```

Windowson a fájl SHA-256 értéke a PowerShell `Get-FileHash -Algorithm SHA256` parancsával ellenőrizhető. Az összeget az adott kiadás ellenőrzőlistájában szereplő értékkel hasonlítsuk össze. Az ellenőrzőösszeg nem helyettesíti a megbízható letöltési forrást vagy a digitális aláírást.

## Frissítés és intézményi telepítés

- A HU build az eredeti alkalmazás önfrissítőjét nem használja. Új verzióhoz erről a tárolóról töltsük le a megfelelő csomagot.
- A natív DEB és MSI az eredeti alkalmazás telepítési azonosítóit használja. Nem párhuzamos telepítésre készült; az eredeti csomag vagy az ArtCraft Launcher frissítése felülírhatja, illetve másik példányt indíthat.
- Az ArtCraft Launcher által korábban telepített Flatpak-változatok felhasználónként is települhetnek. Minden érintett profilban ellenőrizzük és távolítsuk el a régi változatot, különben a menüből akár az angol eredeti indulhat el.
- A telepítést és frissítést az IT-rendszergazda végezze. A felhasználók dokumentumait és beállításait meg kell őrizni; eltávolítás előtt a helyreállítási adatokról is készítsünk mentést.
- A már elmentett felhasználói nyelvi beállítás felülírhatja az alapértelmezést. Ha a program nem magyarul indul, ellenőrizzük a nyelvválasztót és a tényleges indított példányt.

Linuxos ellenőrzési példák rendszergazdáknak:

```bash
dpkg -l | grep -i gridcraft
flatpak list --system --app
sudo -H -u Tanar flatpak list --user --app
```

A `Tanar` a példában szereplő fióknév; a tényleges felhasználónév kis- és nagybetűre érzékeny. A Flatpak parancsok csak akkor alkalmazhatók, ha a Flatpak telepítve van. A natív csomag ellenőrzése és az esetleges régi Flatpak eltávolítása külön művelet.

## Fejlesztőknek és karbantartóknak

A helyi asztali alkalmazás Rust és Cargo segítségével futtatható. A kiadási build a `GRIDCRAFT_HU_DISTRIBUTION=1` fordítási változót használja; a következő példa fejlesztői indítás, nem a teljes kiadási csomagolás:

```powershell
$env:GRIDCRAFT_HU_DISTRIBUTION = "1"
cargo run --release --locked -p gridcraft
```

Az eredeti projekt parancssori automatizálást, MCP-kiszolgálót és JSON vezérlőcsatornát is biztosít. Ezek fejlesztői lehetőségek, nem szükségesek a táblázatkezeléshez. A webes változat az eredeti projektben WebAssembly-alapú; jelen HU kiadás csak Windows/Linux asztali csomagokat készít.

A naplók Linuxon a `~/.config/gridcraft/logs/`, Windowson a `%APPDATA%\GridCraft\logs\` könyvtárban találhatók.

### Automatikus GitHub-kiadások

A `.github/workflows/hu-build.yml` munkafolyamat a `hu-v*` címkékhez készíti a magyar kiadásokat. A Windows és Linux fordítása külön fut, platformonként legfeljebb 240 percig. A sikeres csomagokhoz forráscommit-azonosító és SHA-256 ellenőrzőösszegek készülnek. A publikáló feladat a sikeres platform csomagjait tölti a Releases oldalra; az egyik platform hibája esetén előfordulhat részleges kiadás.

A Rust regressziós tesztek a kiadási workflow-ban szándékosan nem futnak; a csomagolás és a fájlok ellenőrzése továbbra is része a folyamatnak. A sikeres build nem azonos a teljes működési és kompatibilitási teszttel.

Új bináris kiadás esetén először a forrásmódosításokat commitoljuk és a `main` ágra feltöltjük, majd az ehhez a commithoz tartozó új `hu-v*` címkét töltjük fel. Kézi kiadási futtatásnál is a megfelelő címkét válasszuk. A kizárólag README-t érintő módosításokhoz nincs szükség új címkére vagy újrafordításra.

### További dokumentáció

- [Fejlesztési ütemterv](ROADMAP.md)
- [Ismert hiányosságok](docs/gaps.md)
- [Függvénybevitel és lokalizáció](docs/formula-input.md)
- [Függvények lefedettsége](docs/function-parity.md)
- [XLSB-import](docs/xlsb-import.md)
- [ODS-import](docs/ods-import.md)
- [Cellákba helyezett képek](docs/cell-pictures.md)
- [MCP](docs/mcp.md)
- [Az eredeti teljes angol README](https://github.com/storytold/gridcraft#readme)

## Fejlesztési állapot és korlátok

A GridCraft eredeti projektje alfa állapotú. A függvény- és parancskatalógus lefedettsége nem jelenti az összes funkció teljes és hibamentes megvalósítását. Összetett képletek, makrók, nagy munkafüzetek, diagramok és ritka XLSX-formátumok esetén próbadokumentumokkal ellenőrizzük a működést. A magyar felület és a függvények statikus ellenőrzése, valamint helyi próba megtörtént; ez nem teljes Excel-kompatibilitási tanúsítás.

Az intézményi használat előtt ajánlott a valós oktatási dokumentumokon, a használt betűkészletekkel, Windows és Lubuntu alatt is ellenőrizni a megnyitást, szerkesztést, mentést és nyomtatást. A fontos állományokról készítsünk biztonsági másolatot.

## A magyar irodai csomag

| Alkalmazás | Feladat | Tároló |
|---|---|---|
| WordCraft HU | Szövegszerkesztés | [WordCraft-HU](https://github.com/Andras2/WordCraft-HU) |
| GridCraft HU | Táblázatkezelés | [GridCraft-HU](https://github.com/Andras2/GridCraft-HU) |
| DeckCraft HU | Bemutatókészítés | [DeckCraft-HU](https://github.com/Andras2/DeckCraft-HU) |
| PdfCraft HU | PDF-kezelés és -szerkesztés | [PdfCraft-HU](https://github.com/Andras2/PdfCraft-HU) |

A négy alkalmazás külön telepíthető, nem igényli az ArtCraft Launchert. A magyar kiadások állapota és verziója tárolónként eltérhet.

## Licenc és közreműködők

Az eredeti GridCraft kettős licenc alatt érhető el: [MIT](LICENSE-MIT) vagy [Apache-2.0](LICENSE-APACHE). Copyright (c) 2026 ArtCraft Team és a GridCraft közreműködői. A kötelező szerzői és licenctájékoztatók a [NOTICE](NOTICE) fájlban találhatók; az egyes eszközök, képek és betűkészletek saját licencét a [jóváírások](ATTRIBUTION.md) ismertetik.

A magyar képletnevek alapjához a PhpSpreadsheet magyar függvénykatalógusa (MIT) és további, a Microsoft magyar függvénydokumentációjához igazított elnevezések szolgáltak. A forrásmegjelöléseket a magyar képletmodul tartalmazza. A magyar felület, függvénysúgó és területi kiegészítések AI-segített fejlesztéssel készültek.

A magyar kiadás karbantartói tárolója: [Andras2/GridCraft-HU](https://github.com/Andras2/GridCraft-HU). Az eredeti fejlesztők és fordítók munkáját ez a kiadás nem sajátítja ki. Az ArtCraft márkanév és logók külön védjegyfeltételek alá tartoznak; a [márkalicenc](docs/brand/LICENSE-brand.txt) nem engedélyezi a módosított változatok számára az eredeti logók használatát. Ez a README ezért nem jelenít meg ArtCraft-márkalogót.

A magyar főoldal az eredeti forrásdokumentáció alapján készült, a felhasználói funkciókat magyarul összefoglalva. A részletes, eredeti fejlesztői dokumentáció és az egyéb platformok útmutatói továbbra is az [upstream projektben](https://github.com/storytold/gridcraft) olvashatók.
