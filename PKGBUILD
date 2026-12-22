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
sha256sums=('62a7059eece8b055c0ea643db9da9cbbe2168dc7121be13ac7db08b2768ee9b2')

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
