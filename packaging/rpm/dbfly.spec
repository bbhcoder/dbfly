Name:           dbfly
Version:        0.1.0
Release:        1%{?dist}
Summary:        High-performance HTAP edge-native database engine
License:        MIT
URL:            https://github.com/bbhcoder/dbfly
Source0:        https://github.com/bbhcoder/dbfly/archive/refs/tags/v%{version}.tar.gz

BuildRequires:  cargo
BuildRequires:  rust
BuildRequires:  protobuf-compiler

%description
A lightweight, single-binary, multi-tenant HTAP (Hybrid Row + Column) database engine written in Rust.

%prep
%autosetup -n dbfly-%{version}

%build
cargo build --release --bin dbfly

%install
install -Dm755 target/release/dbfly %{buildroot}%{_bindir}/dbfly
install -Dm644 packaging/dbfly.toml %{buildroot}%{_sysconfdir}/dbfly/dbfly.toml
install -Dm644 packaging/systemd/dbfly.service %{buildroot}%{_unitdir}/dbfly.service

%files
%{_bindir}/dbfly
%config(noreplace) %{_sysconfdir}/dbfly/dbfly.toml
%{_unitdir}/dbfly.service

%changelog
* Fri Jan 01 2027 bbhcoder - 0.1.0-1
- Initial release
