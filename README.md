# NeuralRuby

Framework do budowy i trenowania sztucznych sieci neuronowych. Rust jest głównym językiem projektu i udostępnia publiczne API. Użytkownik pisze skrypty w Ruby. Natywne rozszerzenie Ruby napisane w Rust przekazuje operacje tensorowe do wspólnego silnika, który wykonuje obliczenia na karcie graficznej przez Vulkan Compute.

**Status projektu:** zakres wydania `0.0.1` jest zaimplementowany. Obejmuje wybór karty Vulkan, transfer jednowymiarowych tensorów `f32`, dodawanie na GPU z API Rust i Ruby, testy jednostkowe i BDD oraz benchmark `vulkan`. Przebieg `bundle exec rake physical_validation` przeszedł na fizycznej karcie AMD Radeon RX 5500 XT ze sterownikiem RADV. [Wyniki](wiki/Milestone-Notes.md)

- [Roadmapa, matematyka, szkic dokumentacji i scenariusze BDD](ROADMAP.md)
- Budowanie: [Linux](BUILDING_LINUX.md) · [Windows](BUILDING_WINDOWS.md)
- [Inwentarz API NeuralRuby w Ruby](docs/ruby-api-inventory.md)
- [Katalog operatorów i punktów wejścia PyTorch](docs/pytorch-inventory.md)
- [GitHub Issues](https://github.com/InzLukaszFuszara/NeuralRuby/issues)
- [Wiki projektu po angielsku](https://github.com/InzLukaszFuszara/NeuralRuby/wiki)

## Po polsku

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

### Wydania aplikacji

| Platforma | Pakiet |
| --- | --- |
| Linux x86_64 | `NeuralRuby-<wersja>-linux-x86_64.AppImage` |
| Windows x86_64 | `NeuralRuby-<wersja>-windows-x86_64.exe` |

Plan przewiduje wydanie testowe w `0.7.0` i pierwsze stabilne pakiety w `1.0.0`. Oba pakiety będą dostępne na stronie wydania wraz z sumami SHA-256 i instrukcjami PL/EN. Do obliczeń potrzebna będzie karta graficzna ze sterownikiem obsługującym Vulkan 1.2. [GitHub Releases](https://github.com/InzLukaszFuszara/NeuralRuby/releases)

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

Zadanie CI `Interoperability` buduje RoboticRuby i RLearningRuby z commitów przypiętych w [.github/interoperability-peers.yml](.github/interoperability-peers.yml) i uruchamia wspólne scenariusze trzech gemów w jednym procesie Ruby. Lokalnie: `bundle exec rake interoperability`, z `NEURALRUBY_VULKAN_MODE` ustawionym jak przy testach.

GitHub CI nie ma fizycznego GPU. Testy sprzętowe uruchamia się lokalnie na komputerze z kartą obsługującą Vulkan przez `bundle exec rake physical_validation`. Zadanie sprawdza kartę przez `vulkaninfo`, uruchamia testy Rust i Ruby w trybie `physical`, scenariusze `@physical_gpu` i pełny benchmark. Raporty zapisuje w `tmp/physical-validation`. [Kontrakt testów](ROADMAP.md#github-actions-i-github-issues) · [Wymagania na Linuxie](BUILDING_LINUX.md#na-fizycznym-gpu)

### Licencje

- Kod NeuralRuby i przykłady kodu są dostępne na licencji [GNU GPL 3.0](LICENSE), oznaczenie SPDX `GPL-3.0-only`.
- Oryginalny tekst dokumentacji NeuralRuby jest dostępny na licencji [CC BY-SA 4.0](LICENSES/CC-BY-SA-4.0.txt). Przy ponownym użyciu podaj autorstwo „Autorzy NeuralRuby”, wskaż źródło i licencję oraz oznacz zmiany. Udostępniane adaptacje zachowują warunki ShareAlike. [Creative Commons](https://creativecommons.org/licenses/by-sa/4.0/deed.pl)
- Indeks ATen zawiera dane pochodzące z PyTorch. Informacje o prawach do tych materiałów zawiera [licencja źródłowa PyTorch](https://github.com/pytorch/pytorch/blob/0fabc3ba44823f257e70ce397d989c8de5e362c1/LICENSE).
- Repozytorium spełnia [specyfikację REUSE 3.3](https://reuse.software/spec-3.3/). Licencję i prawa autorskie każdego pliku określa nagłówek SPDX albo [REUSE.toml](REUSE.toml), a teksty licencji są w katalogu [LICENSES](LICENSES). CI sprawdza to przez `reuse lint`, lokalnie `bundle exec rake reuse`.

### Dostępność

Dokumentacja ma być czytelna z czytnikiem ekranu i bez myszy:

- Każdy dokument ma jeden nagłówek pierwszego poziomu, a poziomy nagłówków nie są pomijane.
- Obrazy i diagramy mają tekst alternatywny, który przekazuje tę samą informację. Dane z wykresów są też w tabeli albo w tekście.
- Tekst odnośnika opisuje cel, a nie „tutaj” ani goły adres URL.
- Tabele mają wiersz nagłówka.
- Informacja nie zależy wyłącznie od koloru. Dotyczy to też komunikatów błędów i raportów: wyniki benchmarków są dostępne w JSON.

CI sprawdza te reguły w plikach Markdown, lokalnie `bundle exec rake accessibility`.

## English

NeuralRuby is a framework for building and training neural networks. Rust is the primary implementation language and provides the public API. Users write Ruby scripts. A native Ruby extension written in Rust calls the shared engine, which runs tensor operations on a physical GPU through Vulkan Compute.

**Project status:** the `0.0.1` scope is implemented: Vulkan device selection, transfers of one-dimensional `f32` tensors, GPU addition through the Rust and Ruby APIs, unit and BDD tests, and the `vulkan` benchmark. `bundle exec rake physical_validation` passed on a physical AMD Radeon RX 5500 XT with the RADV driver. [Results](wiki/Milestone-Notes.md) The Ruby and Rust examples above show the current API.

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

Hosted CI runs Rust and Ruby tests, Cucumber on Mesa Lavapipe and a benchmark smoke run as their entry points become available. Hosted CI has no physical GPU. On a machine with a Vulkan GPU, run `bundle exec rake physical_validation` to check the device with `vulkaninfo`, run the Rust and Ruby tests in `physical` mode, the `@physical_gpu` scenarios and the full benchmark. Reports are written to `tmp/physical-validation`. The `Interoperability` CI job builds RoboticRuby and RLearningRuby at the commits pinned in [.github/interoperability-peers.yml](.github/interoperability-peers.yml) and runs the shared three-gem scenarios in one Ruby process; run `bundle exec rake interoperability` locally. [CI contract](ROADMAP.md#github-actions-i-github-issues)

### Licenses

- NeuralRuby code and code examples use the [GNU GPL 3.0](LICENSE), SPDX identifier `GPL-3.0-only`.
- Original NeuralRuby documentation uses [CC BY-SA 4.0](LICENSES/CC-BY-SA-4.0.txt). Credit the “NeuralRuby contributors”, link to the source and license, and indicate any changes. ShareAlike applies when sharing adaptations. [Creative Commons](https://creativecommons.org/licenses/by-sa/4.0/)
- The ATen index contains data derived from PyTorch. See the [upstream PyTorch license](https://github.com/pytorch/pytorch/blob/0fabc3ba44823f257e70ce397d989c8de5e362c1/LICENSE) for third-party terms and notices.
- The repository follows the [REUSE Specification 3.3](https://reuse.software/spec-3.3/). An SPDX header or [REUSE.toml](REUSE.toml) gives the copyright and license of every file, and license texts are in [LICENSES](LICENSES). CI runs `reuse lint`; run `bundle exec rake reuse` locally.

### Accessibility

Documentation must work with a screen reader and without a mouse:

- Each document has one level-1 heading, and heading levels are not skipped.
- Images and diagrams have alternative text that conveys the same information. Chart data is also given as a table or text.
- Link text describes the target instead of “here” or a bare URL.
- Tables have a header row.
- No information relies on colour alone, including error messages and reports: benchmark results are also available as JSON.

CI checks these rules in Markdown files; run `bundle exec rake accessibility` locally.
