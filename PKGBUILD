# Maintainer: Vince Altavano <vincenoaha@gmail.com>
pkgname=waitline
pkgver=0.1.0
pkgrel=1
pkgdesc="Calculate file download and upload ETA"
arch=('x86_64')
url="https://github.com/vinsofc/waitline"
license=('GPL-3.0-or-later')
depends=('gtk4' 'libadwaita')
makedepends=('cargo')
source=("$pkgname-$pkgver.tar.gz::$url/archive/refs/tags/v$pkgver.tar.gz")
sha256sums=('a69641046ef840a6668ee9d9d2687b721e178ed27bb32ccaf6dabc0b2d707d06')

build() {
  cd "$pkgname-$pkgver"
  cargo build --release --locked
}

package() {
  cd "$pkgname-$pkgver"
  install -Dm755 "target/release/$pkgname" \
    "$pkgdir/usr/bin/$pkgname"
  install -Dm644 "data/io.github.vinsofc.$pkgname.desktop" \
    "$pkgdir/usr/share/applications/io.github.vinsofc.$pkgname.desktop"
  install -Dm644 "data/icons/hicolor/scalable/apps/io.github.vinsofc.$pkgname.svg" \
    "$pkgdir/usr/share/icons/hicolor/scalable/apps/io.github.vinsofc.$pkgname.svg"
  install -Dm644 "data/io.github.vinsofc.$pkgname.metainfo.xml" \
    "$pkgdir/usr/share/metainfo/io.github.vinsofc.$pkgname.metainfo.xml"
  install -Dm644 LICENSE \
    "$pkgdir/usr/share/licenses/$pkgname/LICENSE"
}
