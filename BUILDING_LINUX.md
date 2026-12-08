# Budowanie NeuralRuby na Linuxie

Instrukcja opisuje budowę crate’a `neuralruby`, natywnego rozszerzenia Ruby `neural_ruby` oraz uruchomienie testów i benchmarku na Linuxie x86_64. Workflow CI używa Ubuntu (`ubuntu-latest`) z Mesa Lavapipe. [Budowanie na Windows](BUILDING_WINDOWS.md)

## Wymagania

| Składnik | Wersja | Do czego |
| --- | --- | --- |
| Rust stable | 1.85 lub nowszy, zalecany aktualny stable | Workspace Cargo (`edition = "2024"`). |
| MRI Ruby z nagłówkami | 3.3 lub nowszy | Gem i rozszerzenie natywne. |
| Bundler | dołączony do Ruby 3.3 | Zależności Ruby z `Gemfile.lock`. |
| Kompilator C, Make, `pkg-config` | z dystrybucji | Budowa rozszerzenia przez `rb-sys`. |
| libclang | 5 lub nowszy, systemowy | `bindgen` generuje wiązania do nagłówków Ruby. |
| Loader Vulkan (`libvulkan.so.1`) | Vulkan 1.2 | Ładowany w czasie działania. Bez niego gem się ładuje, a `Device.vulkan` zwraca `DeviceError`. |
| Sterownik Vulkan | Vulkan 1.2 i kolejka compute | Mesa (AMD, Intel), sterownik NVIDIA albo Lavapipe do testów. |
| `glslc` | opcjonalnie | Tylko po zmianie shaderów w `crates/neuralruby/shaders`. |
| `vulkaninfo` | opcjonalnie | Diagnostyka urządzeń. |

Skompilowany SPIR-V jest częścią repozytorium, więc zwykła budowa nie wymaga `glslc`.

## Instalacja pakietów

### Ubuntu i Debian

Ubuntu 24.04 dostarcza Ruby 3.2, dlatego Ruby 3.3 instalujemy przez `rbenv` (niżej) albo inny menedżer wersji. Pakiety systemowe:

```bash
sudo apt-get update
sudo apt-get install -y build-essential pkg-config git curl libclang-dev \
  libvulkan1 vulkan-tools mesa-vulkan-drivers glslc \
  libssl-dev libyaml-dev zlib1g-dev libffi-dev libreadline-dev
```

### Fedora

```bash
sudo dnf install -y gcc gcc-c++ make pkgconf-pkg-config git clang-devel \
  ruby ruby-devel rubygem-bundler \
  vulkan-loader vulkan-tools mesa-vulkan-drivers glslc
```

Fedora 40 i nowsze mają Ruby 3.3 lub nowszy w repozytorium.

### Arch Linux

```bash
sudo pacman -S --needed base-devel git clang ruby rubygems \
  vulkan-icd-loader vulkan-tools vulkan-swrast shaderc
```

`vulkan-swrast` zawiera Lavapipe. Sterowniki sprzętowe to `vulkan-radeon` (AMD), `vulkan-intel` (Intel) i `nvidia-utils` (NVIDIA).

### Bazzite i inne systemy Fedora Atomic

Bazzite, Aurora, Bluefin i Silverblue mają niezmienny system bazowy, więc `dnf install` nie działa na hoście. Zamiast nakładać pakiety przez `rpm-ostree`, zbuduj NeuralRuby w distroboksie z Fedorą. Distrobox współdzieli z hostem katalog domowy i urządzenia `/dev/dri`, więc kontener widzi kartę graficzną. Sterownik Vulkan (Mesa) instalujesz w kontenerze.

```bash
distrobox create -n neuralruby -i registry.fedoraproject.org/fedora:latest
```

Na karcie NVIDIA ze sterownikiem własnościowym dodaj `--nvidia`, aby distrobox udostępnił w kontenerze sterownik z hosta:

```bash
distrobox create -n neuralruby -i registry.fedoraproject.org/fedora:latest --nvidia
```

```bash
distrobox enter neuralruby
```

W kontenerze zainstaluj te same pakiety co na Fedorze:

```bash
sudo dnf install -y gcc gcc-c++ make pkgconf-pkg-config git clang-devel \
  ruby ruby-devel rubygem-bundler \
  vulkan-loader vulkan-tools mesa-vulkan-drivers glslc
```

Rust instaluje się przez rustup jak niżej. Trafia do `~/.cargo`, który jest wspólny dla hosta i kontenera. Przed budową sprawdź w kontenerze, że `vulkaninfo --summary` pokazuje kartę z `deviceType` równym `PHYSICAL_DEVICE_TYPE_DISCRETE_GPU` lub `PHYSICAL_DEVICE_TYPE_INTEGRATED_GPU`. Wszystkie dalsze polecenia z tej instrukcji, w tym `bundle exec rake physical_validation`, uruchamiaj wewnątrz kontenera.

### Ruby 3.3 przez rbenv

Użyj tego wariantu, gdy dystrybucja ma Ruby starsze niż 3.3:

```bash
git clone https://github.com/rbenv/rbenv.git ~/.rbenv
git clone https://github.com/rbenv/ruby-build.git ~/.rbenv/plugins/ruby-build
echo 'eval "$(~/.rbenv/bin/rbenv init - bash)"' >> ~/.bashrc
exec "$SHELL"
```

```bash
rbenv install 3.3.6
```

```bash
rbenv global 3.3.6
```

### Rust

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --profile minimal --component rustfmt --component clippy
```

```bash
source "$HOME/.cargo/env"
```

## Sprawdzenie Vulkan

```bash
vulkaninfo --summary
```

Wynik powinien zawierać urządzenie z `apiVersion` co najmniej 1.2. `deviceType` decyduje o trybie NeuralRuby:

| `deviceType` | `NEURALRUBY_VULKAN_MODE` |
| --- | --- |
| `PHYSICAL_DEVICE_TYPE_DISCRETE_GPU`, `PHYSICAL_DEVICE_TYPE_INTEGRATED_GPU` | `physical` (domyślny) |
| `PHYSICAL_DEVICE_TYPE_CPU` (llvmpipe, Lavapipe) | `software` |

Indeks w `Device.vulkan(index:)` liczy tylko urządzenia dopuszczone przez tryb, w kolejności zwracanej przez Vulkan.

## Budowa

W katalogu głównym repozytorium:

```bash
bundle install
```

```bash
cargo build --locked --workspace
```

```bash
bundle exec rake compile
```

```bash
bundle exec ruby -Ilib -e 'require "neural_ruby"; puts NeuralRuby::VERSION'
```

`rake compile` buduje rozszerzenie w profilu release i kopiuje je do `lib/neural_ruby/neural_ruby.so`. Ostatnie polecenie wypisuje `0.0.1` i nie wymaga GPU.

Pierwszy skrypt na karcie graficznej:

```bash
bundle exec ruby -Ilib -e '
  require "neural_ruby"
  gpu = NeuralRuby::Device.vulkan(index: 0)
  p gpu
  a = NeuralRuby.tensor([1.0, 2.0], dtype: :f32, device: gpu)
  b = NeuralRuby.tensor([3.0, 4.0], dtype: :f32, device: gpu)
  p (a + b).to_a'
```

## Testy

Testy wymagające urządzenia są pomijane, gdy `NEURALRUBY_VULKAN_MODE` nie jest ustawione. Test Rust rozszerzenia osadza MRI w procesie, dlatego `cargo test` potrzebuje katalogu biblioteki Ruby w `LD_LIBRARY_PATH`, jeśli Ruby jest poza ścieżkami systemowego linkera (np. z `rbenv`).

### Na programowym Vulkanie (bez karty)

```bash
export NEURALRUBY_VULKAN_MODE=software
export VK_DRIVER_FILES=/usr/share/vulkan/icd.d/lvp_icd.json
export LD_LIBRARY_PATH="$(ruby -rrbconfig -e 'print RbConfig::CONFIG.fetch("libdir")')${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"
```

Na Arch Linux plik ICD Lavapipe to `/usr/share/vulkan/icd.d/lvp_icd.x86_64.json`. Następnie:

```bash
cargo fmt --all -- --check
```

```bash
cargo clippy --locked --workspace --all-targets -- -D warnings
```

```bash
cargo test --locked --workspace
```

```bash
bundle exec rubocop
```

```bash
bundle exec rake test
```

```bash
bundle exec cucumber --tags 'not @physical_gpu'
```

### Na fizycznym GPU

```bash
export NEURALRUBY_VULKAN_MODE=physical
unset VK_DRIVER_FILES
```

```bash
cargo test --locked -p neuralruby
```

```bash
bundle exec rake test
```

```bash
bundle exec cucumber --tags '@physical_gpu'
```

Zadanie `physical_validation` wykonuje to samo co polecenia powyżej, dodaje pełny benchmark i zapisuje raporty wydania w `tmp/physical-validation`: `vulkan.txt`, `environment.txt`, logi testów, `bdd.json` i `benchmark.json`. Przerywa pracę, gdy `vulkaninfo` nie pokazuje karty zintegrowanej lub dedykowanej:

```bash
bundle exec rake physical_validation
```

## Benchmark

```bash
NEURALRUBY_BENCH_MODE=smoke cargo bench --locked -p neuralruby --bench vulkan
```

`smoke` wykonuje krótki przebieg dla 1 024 i 65 536 elementów. `full` (domyślny) mierzy 1 024, 65 536 i 1 048 576 elementów, z 5 przebiegami rozgrzewki i 50 pomiarami. Raport JSON trafia do `target/neuralruby-bench.json` albo do `NEURALRUBY_BENCH_OUTPUT`. Część Ruby uruchamia się, gdy wcześniej wykonano `bundle exec rake compile`. W przeciwnym razie pole `ruby_status` podaje powód pominięcia.

## Shadery

Po zmianie pliku `.comp` wygeneruj SPIR-V i dołącz go do commita:

```bash
bundle exec rake shaders
```

## Claude Desktop na Bazzite (Remote Control)

Claude może uruchomić testy na fizycznym GPU, w tym `bundle exec rake physical_validation`, gdy udostępnisz mu katalog repozytorium przez Remote Control w aplikacji Claude Desktop. Oficjalna wersja Claude Desktop na Linuksa jest w becie i jest dostępna tylko jako paczka `.deb` dla Debiana i Ubuntu. Bazzite jest systemem niezmiennym (Fedora Atomic), więc zwykłe `dnf install` tu nie działa. Na Bazzite są trzy sensowne drogi.

Niezależnie od wybranej drogi, beta na Linuksa nie ma Computer Use (sterowania aplikacjami i ekranem) ani dyktowania głosowego.

### 1. Skrypt claude-desktop-rpm (zalecany)

[claude-desktop-rpm](https://github.com/ajithakdev/claude-desktop-rpm) to skrypt społeczności, który instaluje oficjalną aplikację Anthropic bez zmian. Pasuje do Bazzite, bo sama instalacja nie wymaga `sudo`. Aplikacja, launcher, wpis w menu i ikony trafiają do `~/.local`. Do `~/.config` trafia timer systemd użytkownika, który codziennie sprawdza aktualizacje. Według komentarzy pod artykułem w Fedora Magazine skrypt działa na Aurorze (Universal Blue) i na Silverblue. Bazzite należy do tej samej rodziny, więc powinien działać także tam.

Sprawdź, czy masz wymagane narzędzia: `curl`, `gpg`, `ar` (z binutils) i `tar`:

```bash
which curl gpg ar tar
```

Jeśli niczego nie brakuje, pobierz skrypt, sprawdź sumę kontrolną i zainstaluj:

```bash
curl -fLO https://github.com/ajithakdev/claude-desktop-rpm/releases/latest/download/claude-desktop-rpm.sh
curl -fLO https://github.com/ajithakdev/claude-desktop-rpm/releases/latest/download/SHA256SUMS
sha256sum -c SHA256SUMS --ignore-missing
```

```bash
chmod +x claude-desktop-rpm.sh && ./claude-desktop-rpm.sh install
```

Jeśli brakuje `ar`, nie musisz nakładać pakietu na system. Uruchom skrypt w distroboksie z Fedorą, np. w kontenerze `neuralruby` z sekcji [Bazzite i inne systemy Fedora Atomic](#bazzite-i-inne-systemy-fedora-atomic). Distrobox współdzieli katalog domowy z hostem, więc aplikacja i tak trafi do `~/.local` na Bazzite:

```bash
distrobox enter neuralruby
sudo dnf install -y curl gnupg2 binutils tar
```

Potem wykonaj w kontenerze te same polecenia co wyżej. Gdy coś nie działa, uruchom:

```bash
claude-desktop-rpm doctor
```

**Cowork** to osobny krok. Polecenie `claude-desktop-rpm cowork` instaluje przez `dnf` pakiety `qemu-system-x86-core`, `edk2-ovmf` i `virtiofsd` oraz dodaje użytkownika do grupy `kvm`. Na Bazzite `dnf` w ten sposób nie działa, więc pakiety trzeba nałożyć samodzielnie i zrestartować komputer:

```bash
rpm-ostree install qemu-system-x86-core edk2-ovmf virtiofsd
```

Pliki maszyny wirtualnej Cowork zajmują około 12 GB w `~/.config/Claude`.

### 2. Distrobox z Ubuntu i oficjalnym repozytorium apt

Ta droga jest w pełni oficjalna. Utwórz kontener Ubuntu 24.04 i zainstaluj w nim Claude według [instrukcji Anthropic](https://code.claude.com/docs/en/desktop-linux), kończąc na `sudo apt update && sudo apt install claude-desktop`:

```bash
distrobox create -n ubuntu -i ubuntu:24.04
distrobox enter ubuntu
```

Następnie wyeksportuj aplikację, aby pojawiła się w menu na hoście:

```bash
distrobox-export --app claude-desktop
```

Aktualizacje przychodzą przez `apt` w kontenerze. Wadą tej drogi jest to, że Cowork z KVM trudniej uruchomić w kontenerze.

### 3. AppImage z projektu claude-desktop-debian

[aaddrick/claude-desktop-debian](https://github.com/aaddrick/claude-desktop-debian) to nieoficjalny projekt, który przepakowuje oficjalną paczkę `.deb` na `.rpm`, AppImage i AUR. AppImage najwygodniej dodać przez Gear Lever, dostępny na Bazzite. Paczki z tego projektu nazywają się `claude-desktop-unofficial` i mogą być zainstalowane obok oficjalnego `claude-desktop`. Oba programy korzystają jednak z `~/.config/Claude`, więc naraz może działać tylko jeden.

## Rozwiązywanie problemów

| Objaw | Przyczyna i rozwiązanie |
| --- | --- |
| `Vulkan is unavailable: the Vulkan loader could not be loaded` | Brak `libvulkan.so.1`. Zainstaluj `libvulkan1`, `vulkan-loader` albo `vulkan-icd-loader`. |
| `no physical Vulkan compute device was found` | Brak sterownika karty albo działasz w kontenerze lub maszynie wirtualnej bez GPU. Sprawdź `vulkaninfo --summary`. Do testów ustaw `NEURALRUBY_VULKAN_MODE=software` z Lavapipe. |
| `physical Vulkan device index 1 is out of range` | Tryb dopuszcza mniej urządzeń. Indeksy liczą tylko urządzenia danego trybu. |
| `Unable to find libclang` podczas `rake compile` | Zainstaluj `libclang-dev` lub `clang-devel` albo ustaw `LIBCLANG_PATH` na katalog z `libclang.so`. |
| `libruby.so.3.3: cannot open shared object file` w `cargo test` | Dodaj `RbConfig::CONFIG["libdir"]` do `LD_LIBRARY_PATH`, jak w sekcji testów. |
| `cannot load such file -- neural_ruby/neural_ruby` | Rozszerzenie nie jest zbudowane. Uruchom `bundle exec rake compile`. |
| Bazzite: `dnf: command not found` lub błąd zapisu do systemu | System bazowy jest niezmienny. Instaluj pakiety w distroboksie, jak w sekcji [Bazzite i inne systemy Fedora Atomic](#bazzite-i-inne-systemy-fedora-atomic). |
| WSL2 | Vulkan na GPU wymaga Mesa z obsługą `dzn` i aktualnego sterownika Windows. Do testów użyj trybu `software`. |

## English summary

Install Rust stable, MRI Ruby 3.3+ with headers, Bundler, a C toolchain, libclang and the Vulkan loader with a Vulkan 1.2 driver, using the package lists above for Ubuntu, Fedora or Arch. Run `bundle install`, `cargo build --locked --workspace` and `bundle exec rake compile`. Set `NEURALRUBY_VULKAN_MODE=software` and `VK_DRIVER_FILES` to the Lavapipe ICD to run every test without a GPU. Use `physical` on a machine with an integrated or discrete GPU. Add Ruby's `libdir` to `LD_LIBRARY_PATH` for `cargo test` when Ruby is installed outside the system linker paths. `cargo bench -p neuralruby --bench vulkan` writes a JSON report, and `bundle exec rake shaders` regenerates the committed SPIR-V. On Bazzite and other Fedora Atomic systems, build inside a Fedora distrobox (add `--nvidia` for the proprietary NVIDIA driver). To let Claude run the GPU tests through Remote Control, install Claude Desktop with the community `claude-desktop-rpm` script, the official apt package in an Ubuntu distrobox, or the unofficial AppImage. The Linux beta has no Computer Use or voice dictation.
