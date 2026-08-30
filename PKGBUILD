# Maintainer: Your Name <you@example.com>
pkgname=powerd
pkgver=0.1.0
pkgrel=1
pkgdesc="Adaptive power/performance daemon for laptops (load-based CPU governor + EPP switching)"
arch=('x86_64')
url="https://github.com/yourname/powerd"
license=('MIT')
depends=('systemd')
makedepends=('rust' 'cargo')
source=("$pkgname-$pkgver.tar.gz::https://github.com/yourname/powerd/archive/refs/tags/v$pkgver.tar.gz")
sha256sums=('SKIP')

build() {
  cd "$pkgname-$pkgver"
  cargo build --release --locked
}

package() {
  cd "$pkgname-$pkgver"
  install -Dm755 target/release/powerd "$pkgdir/usr/bin/powerd"
  install -Dm644 powerd.service "$pkgdir/usr/lib/systemd/system/powerd.service"
  install -Dm644 config.toml "$pkgdir/etc/powerd/config.toml"
}
