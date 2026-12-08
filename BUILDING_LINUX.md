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

## Rozwiązywanie problemów

| Objaw | Przyczyna i rozwiązanie |
| --- | --- |
| `Vulkan is unavailable: the Vulkan loader could not be loaded` | Brak `libvulkan.so.1`. Zainstaluj `libvulkan1`, `vulkan-loader` albo `vulkan-icd-loader`. |
| `no physical Vulkan compute device was found` | Brak sterownika karty albo działasz w kontenerze lub maszynie wirtualnej bez GPU. Sprawdź `vulkaninfo --summary`. Do testów ustaw `NEURALRUBY_VULKAN_MODE=software` z Lavapipe. |
| `physical Vulkan device index 1 is out of range` | Tryb dopuszcza mniej urządzeń. Indeksy liczą tylko urządzenia danego trybu. |
| `Unable to find libclang` podczas `rake compile` | Zainstaluj `libclang-dev` lub `clang-devel` albo ustaw `LIBCLANG_PATH` na katalog z `libclang.so`. |
| `libruby.so.3.3: cannot open shared object file` w `cargo test` | Dodaj `RbConfig::CONFIG["libdir"]` do `LD_LIBRARY_PATH`, jak w sekcji testów. |
| `cannot load such file -- neural_ruby/neural_ruby` | Rozszerzenie nie jest zbudowane. Uruchom `bundle exec rake compile`. |
| WSL2 | Vulkan na GPU wymaga Mesa z obsługą `dzn` i aktualnego sterownika Windows. Do testów użyj trybu `software`. |

## English summary

Install Rust stable, MRI Ruby 3.3+ with headers, Bundler, a C toolchain, libclang and the Vulkan loader with a Vulkan 1.2 driver, using the package lists above for Ubuntu, Fedora or Arch. Run `bundle install`, `cargo build --locked --workspace` and `bundle exec rake compile`. Set `NEURALRUBY_VULKAN_MODE=software` and `VK_DRIVER_FILES` to the Lavapipe ICD to run every test without a GPU. Use `physical` on a machine with an integrated or discrete GPU. Add Ruby's `libdir` to `LD_LIBRARY_PATH` for `cargo test` when Ruby is installed outside the system linker paths. `cargo bench -p neuralruby --bench vulkan` writes a JSON report, and `bundle exec rake shaders` regenerates the committed SPIR-V.
