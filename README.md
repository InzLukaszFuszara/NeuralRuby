# NeuralRuby

Framework do budowy i trenowania sztucznych sieci neuronowych. Rust jest głównym językiem projektu i udostępnia publiczne API. Użytkownik pisze skrypty w Ruby. Natywne rozszerzenie Ruby napisane w Rust przekazuje operacje tensorowe do wspólnego silnika, który wykonuje obliczenia na karcie graficznej przez Vulkan Compute.

**Status projektu:** zakres wydania `0.0.1` jest zaimplementowany. Obejmuje wybór karty Vulkan, transfer jednowymiarowych tensorów `f32`, dodawanie na GPU z API Rust i Ruby, testy jednostkowe i BDD oraz benchmark `vulkan`. Przed oznaczeniem wydania potrzebny jest przebieg `bundle exec rake physical_validation` na fizycznym GPU.

- [Roadmapa, matematyka, szkic dokumentacji i scenariusze BDD](ROADMAP.md)
- Budowanie: [Linux](BUILDING_LINUX.md) · [Windows](BUILDING_WINDOWS.md)
- [Inwentarz API NeuralRuby w Ruby](docs/ruby-api-inventory.md)
- [Katalog operatorów i punktów wejścia PyTorch](docs/pytorch-inventory.md)
- [GitHub Issues](https://github.com/InzLukaszFuszara/NeuralRuby/issues)
- [Wiki projektu po angielsku](https://github.com/InzLukaszFuszara/NeuralRuby/wiki)

### Przykładowy skrypt

Poniższy przykład używa API wersji `0.0.1`.

```ruby
require "neural_ruby"

gpu = NeuralRuby::Device.vulkan(index: 0)
a = NeuralRuby.tensor([1.0, 2.0], dtype: :f32, device: gpu)
b = NeuralRuby.tensor([3.0, 4.0], dtype: :f32, device: gpu)
puts (a + b).to_a.inspect # [4.0, 6.0]
```

`Device.vulkan` wybiera fizyczną kartę, a `to_a` czeka na wynik i kopiuje go do pamięci dostępnej z Ruby. Ten sam przykład w Rust:

```rust
use neuralruby::{Device, Tensor};

let gpu = Device::vulkan(0)?;
let a = Tensor::from_slice(&gpu, &[1.0, 2.0])?;
let b = Tensor::from_slice(&gpu, &[3.0, 4.0])?;
assert_eq!(a.add(&b)?.to_vec()?, [4.0, 6.0]);
```

Brak karty, nieznany tryb lub zły indeks dają w Rust `Error`, a w Ruby `NeuralRuby::DeviceError`. Pusty tensor i tensory o różnych długościach dają `NeuralRuby::ShapeError`. `Device#info` zwraca nazwę karty, sterownik i limity, a `Device#stats` liczy wykonane polecenia compute i transfery. Zgłoszenie funkcji w GitHub Issues powinno zawierać wersję docelową, kontrakt API, matematykę, oczekiwane zachowanie BDD i wymagania dotyczące urządzenia.

### Budowanie natywnego rozszerzenia

Pełne instrukcje: [Linux](BUILDING_LINUX.md) i [Windows](BUILDING_WINDOWS.md). Na Linuxie x86_64 użyj MRI Ruby 3.3 lub nowszego z nagłówkami, Bundlera, stabilnego Rust, kompilatora C, Make i libclang. W katalogu głównym uruchom:

```sh
bundle install
cargo test --locked --workspace
bundle exec rake compile
bundle exec ruby -Ilib -e 'require "neural_ruby"; puts NeuralRuby::VERSION'
bundle exec rake test
```

Sprawdzenie ładowania gema wypisuje `0.0.1` i działa także bez GPU. Do obliczeń potrzebny jest loader Vulkan (`libvulkan1`) i sterownik Vulkan 1.2.

Zmienna `NEURALRUBY_VULKAN_MODE` wybiera politykę urządzeń. Domyślna wartość `physical` dopuszcza karty zintegrowane i dedykowane, a `software` dopuszcza programowe implementacje, takie jak Mesa Lavapipe. Ruby może też podać `NeuralRuby::Device.vulkan(index: 0, mode: :software)`. Testy wymagające urządzenia są pomijane, gdy zmienna nie jest ustawiona. Na Ubuntu można je uruchomić bez karty:

```sh
sudo apt-get install glslc libvulkan1 mesa-vulkan-drivers vulkan-tools
export NEURALRUBY_VULKAN_MODE=software
export VK_DRIVER_FILES=/usr/share/vulkan/icd.d/lvp_icd.json
cargo test --locked --workspace
bundle exec rake test
bundle exec cucumber --tags 'not @physical_gpu'
NEURALRUBY_BENCH_MODE=smoke cargo bench --locked -p neuralruby --bench vulkan
```

Benchmark zapisuje raport JSON do `target/neuralruby-bench.json` albo do ścieżki z `NEURALRUBY_BENCH_OUTPUT`. Shader GLSL leży w `crates/neuralruby/shaders`, a skompilowany SPIR-V jest częścią repozytorium. Po zmianie shadera uruchom `bundle exec rake shaders`.

Jeśli Ruby jest zainstalowane poza ścieżkami systemowego linkera, dołącz katalog z `RbConfig::CONFIG["libdir"]` do `LD_LIBRARY_PATH` na czas `cargo test`. Test granicy ABI osadza MRI w procesie Rust.

### Application releases / Wydania aplikacji

| Platform / Platforma | Release asset / Plik wydania |
| --- | --- |
| Linux x86_64 | `NeuralRuby-<version>-linux-x86_64.AppImage` |
| Windows x86_64 | `NeuralRuby-<version>-windows-x86_64.exe` |

The release plan targets a packaging preview in `0.7.0` and stable packages in `1.0.0`. The assets and SHA-256 checksums will be attached to the matching GitHub Release. Each package must run a Ruby smoke script with its bundled native extension. GPU workloads require a Vulkan 1.2 driver and stable packages require verification on a physical GPU.

Plan przewiduje wydanie testowe w `0.7.0` i stabilne pakiety w `1.0.0`. Pliki i sumy SHA-256 trafią do odpowiedniego wydania GitHub. Każdy pakiet musi uruchamiać próbny skrypt Ruby z dołączonym rozszerzeniem natywnym. Obliczenia GPU wymagają sterownika Vulkan 1.2, a wydanie stabilne wymaga weryfikacji na fizycznej karcie.

[GitHub Releases](https://github.com/InzLukaszFuszara/NeuralRuby/releases) · [Packaging and publication / Pakowanie i publikacja (#13)](https://github.com/InzLukaszFuszara/NeuralRuby/issues/13)

### Formatowanie i lintowanie Rust

Uruchamiaj te polecenia z katalogu głównego repozytorium.

```sh
rustup component add rustfmt clippy
cargo fmt --all
cargo clippy --workspace --all-targets -- -D warnings
```

`cargo fmt --all` formatuje pliki Rust. Clippy analizuje wszystkie cele kompilacji w workspace i traktuje ostrzeżenia jak błędy. W CI `cargo fmt --all -- --check` weryfikuje formatowanie bez zapisywania plików.

### Testy i benchmarki w CI

Workflow `CI` uruchamia testy Cargo, Minitest, RuboCop i scenariusze Cucumber na runnerze GitHub z programowym Vulkanem Mesa Lavapipe. Próba benchmarku sprawdza jego uruchomienie i raport JSON. W fazie dokumentacji podsumowanie CI wskazuje brakujące manifesty i cele.

GitHub CI nie ma fizycznego GPU. Testy sprzętowe uruchamia się lokalnie na komputerze z kartą obsługującą Vulkan przez `bundle exec rake physical_validation`. Zadanie sprawdza kartę przez `vulkaninfo`, uruchamia testy Rust i Ruby w trybie `physical`, scenariusze `@physical_gpu` i pełny benchmark. Raporty zapisuje w `tmp/physical-validation`. [Kontrakt testów](ROADMAP.md#github-actions-i-github-issues) · [Wymagania na Linuxie](BUILDING_LINUX.md#na-fizycznym-gpu)

### Licencje

- Kod NeuralRuby i przykłady kodu są dostępne na licencji [GNU GPL 3.0](LICENSE), oznaczenie SPDX `GPL-3.0-only`.
- Oryginalny tekst dokumentacji NeuralRuby jest dostępny na licencji [CC BY-SA 4.0](LICENSES/CC-BY-SA-4.0.txt). Przy ponownym użyciu podaj autorstwo „Autorzy NeuralRuby”, wskaż źródło i licencję oraz oznacz zmiany. Udostępniane adaptacje zachowują warunki ShareAlike. [Creative Commons](https://creativecommons.org/licenses/by-sa/4.0/deed.pl)
- Indeks ATen zawiera dane pochodzące z PyTorch. Informacje o prawach do tych materiałów zawiera [licencja źródłowa PyTorch](https://github.com/pytorch/pytorch/blob/0fabc3ba44823f257e70ce397d989c8de5e362c1/LICENSE).

## English

NeuralRuby is a framework for building and training neural networks. Rust is the primary implementation language and provides the public API. Users write Ruby scripts. A native Ruby extension written in Rust calls the shared engine, which runs tensor operations on a physical GPU through Vulkan Compute.

**Project status:** the `0.0.1` scope is implemented: Vulkan device selection, transfers of one-dimensional `f32` tensors, GPU addition through the Rust and Ruby APIs, unit and BDD tests, and the `vulkan` benchmark. The release still needs a `bundle exec rake physical_validation` run on a physical GPU before it is tagged. The Ruby and Rust examples above show the current API.

- [Roadmap, mathematics, documentation outline and BDD scenarios](ROADMAP.md#english-roadmap)
- Building: [Linux](BUILDING_LINUX.md) · [Windows](BUILDING_WINDOWS.md)
- [NeuralRuby Ruby API inventory](docs/ruby-api-inventory.md)
- [PyTorch operators and entry points](docs/pytorch-inventory.md)
- [GitHub Issues](https://github.com/InzLukaszFuszara/NeuralRuby/issues)
- [Project Wiki](https://github.com/InzLukaszFuszara/NeuralRuby/wiki)

Report a feature with its target version, API contract, mathematical definition, BDD acceptance criteria and device requirements. Core user documentation and Ruby examples are planned in Polish and English.

### Wiki publishing

Edit the English pages in `wiki/` in a pull request. Add a milestone summary to `wiki/Milestone-Notes.md` before closing its GitHub milestone. The **Publish Wiki** workflow publishes changes from `main` and refreshes the closed milestone index when milestone status changes. It can also be run manually from `main`.

The workflow uses the GitHub Actions token by default. If GitHub denies Wiki Git writes with that token, a repository maintainer can configure the `WIKI_PUSH_TOKEN` Actions secret with a credential authorized to push to the Wiki. Pages managed by the workflow should be edited in `wiki/`, where changes can be reviewed before publishing.

### Application releases

NeuralRuby will ship a Linux x86_64 AppImage and a Windows x86_64 EXE, starting with a preview in `0.7.0` and stable packages in `1.0.0`. Both downloads will include SHA-256 checksums and instructions in Polish and English. GPU computation will require a graphics driver with Vulkan 1.2 support. [GitHub Releases](https://github.com/InzLukaszFuszara/NeuralRuby/releases)

### Rust formatting and linting

Run the [formatting and linting commands](#formatowanie-i-lintowanie-rust) from the repository root. `cargo fmt --all` formats Rust files. `cargo clippy --workspace --all-targets -- -D warnings` lints all workspace targets and treats warnings as errors. CI checks formatting with `cargo fmt --all -- --check`.

### Building the native extension

On Linux x86_64, install MRI Ruby 3.3 or later with headers, Bundler, stable Rust, a C compiler, Make and libclang. Run the [build and test commands](#budowanie-natywnego-rozszerzenia) from the repository root. The gem loads without a GPU. Computation needs the Vulkan loader and a Vulkan 1.2 driver. `NEURALRUBY_VULKAN_MODE` selects the device policy: `physical` (default) accepts integrated and discrete GPUs, while `software` accepts CPU implementations such as Mesa Lavapipe. Device failures raise `NeuralRuby::DeviceError`; empty or mismatched tensors raise `NeuralRuby::ShapeError`. Tests that need a device are skipped unless the variable is set. The [software Vulkan commands](#budowanie-natywnego-rozszerzenia) run the full suite and the benchmark smoke test without a GPU. After editing a GLSL shader, regenerate the committed SPIR-V with `bundle exec rake shaders`.

For Ruby installations outside the system linker's search paths, add the directory from `RbConfig::CONFIG["libdir"]` to `LD_LIBRARY_PATH` for `cargo test`. The ABI test embeds MRI in the Rust process.

### CI tests and benchmarks

Hosted CI runs Rust and Ruby tests, Cucumber on Mesa Lavapipe and a benchmark smoke run as their entry points become available. Hosted CI has no physical GPU. On a machine with a Vulkan GPU, run `bundle exec rake physical_validation` to check the device with `vulkaninfo`, run the Rust and Ruby tests in `physical` mode, the `@physical_gpu` scenarios and the full benchmark. Reports are written to `tmp/physical-validation`. [CI contract](ROADMAP.md#github-actions-i-github-issues)

### Licenses

- NeuralRuby code and code examples use the [GNU GPL 3.0](LICENSE), SPDX identifier `GPL-3.0-only`.
- Original NeuralRuby documentation uses [CC BY-SA 4.0](LICENSES/CC-BY-SA-4.0.txt). Credit the “NeuralRuby contributors”, link to the source and license, and indicate any changes. ShareAlike applies when sharing adaptations. [Creative Commons](https://creativecommons.org/licenses/by-sa/4.0/)
- The ATen index contains data derived from PyTorch. See the [upstream PyTorch license](https://github.com/pytorch/pytorch/blob/0fabc3ba44823f257e70ce397d989c8de5e362c1/LICENSE) for third-party terms and notices.
