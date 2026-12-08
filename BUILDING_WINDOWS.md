# Budowanie NeuralRuby na Windows

Instrukcja opisuje budowę crate’a `neuralruby`, natywnego rozszerzenia Ruby `neural_ruby` oraz uruchomienie testów i benchmarku na Windows 10 lub 11 x86_64. [Budowanie na Linuxie](BUILDING_LINUX.md)

> **Status.** CI projektu działa obecnie na Linuxie. Ścieżka Windows opiera się na wspieranej konfiguracji `rb-sys` dla RubyInstaller, ale nie ma jeszcze przebiegu CI. Runner Windows i pakiet `.exe` są planowane w wydaniu `0.7.0`. Zgłoś w [GitHub Issues](https://github.com/InzLukaszFuszara/NeuralRuby/issues) każdy krok, który działa inaczej niż tutaj.

## Wymagania

| Składnik | Wersja | Do czego |
| --- | --- | --- |
| RubyInstaller z DevKit | Ruby+Devkit 3.3 lub nowszy (x64, UCRT) | Ruby, nagłówki, MSYS2 i kompilator GCC. |
| Rust stable, toolchain GNU | `stable-x86_64-pc-windows-gnu` | Ruby z RubyInstaller używa platformy `x64-mingw-ucrt`, której odpowiada cel Rust `x86_64-pc-windows-gnu`. |
| libclang z MSYS2 | `mingw-w64-ucrt-x86_64-clang` | `bindgen` generuje wiązania do nagłówków Ruby. |
| Sterownik karty z Vulkan 1.2 | aktualny sterownik AMD, Intel lub NVIDIA | Dostarcza `vulkan-1.dll` i sterownik Vulkan. |
| Vulkan SDK (LunarG) | opcjonalnie | `vulkaninfo` do diagnostyki i `glslc` do zmian shaderów. |
| Git for Windows | aktualny | Pobranie repozytorium. |

Skompilowany SPIR-V jest częścią repozytorium, więc zwykła budowa nie wymaga `glslc`. Plik `.gitattributes` oznacza `*.spv` jako binarne, aby Git nie zmieniał w nich końców linii.

## Instalacja

### Ruby i DevKit

1. Pobierz **Ruby+Devkit 3.3.x (x64)** ze strony [RubyInstaller](https://rubyinstaller.org/downloads/) i zainstaluj z opcją dodania Ruby do `PATH`.
2. Na końcu instalatora uruchom `ridk install` i wybierz opcję 3 (MSYS2 i toolchain MINGW).
3. Doinstaluj libclang w środowisku UCRT64:

```powershell
ridk exec pacman -S --needed --noconfirm mingw-w64-ucrt-x86_64-clang
```

```powershell
ruby -v
```

Wynik powinien zawierać `x64-mingw-ucrt`.

### Rust

Zainstaluj [rustup](https://rustup.rs/), a następnie ustaw toolchain GNU jako domyślny:

```powershell
rustup toolchain install stable-x86_64-pc-windows-gnu --profile minimal --component rustfmt --component clippy
```

```powershell
rustup default stable-x86_64-pc-windows-gnu
```

Toolchain MSVC zbuduje sam crate `neuralruby`, ale nie połączy się z Ruby z RubyInstaller. Używaj toolchainu GNU dla całego workspace.

### Vulkan

Sterownik karty instaluje `vulkan-1.dll` w `C:\Windows\System32`. Do diagnostyki zainstaluj [Vulkan SDK](https://vulkan.lunarg.com/sdk/home#windows) i uruchom:

```powershell
vulkaninfo --summary
```

Wynik powinien zawierać urządzenie z `apiVersion` co najmniej 1.2 i `deviceType` równym `PHYSICAL_DEVICE_TYPE_DISCRETE_GPU` albo `PHYSICAL_DEVICE_TYPE_INTEGRATED_GPU`. Domyślny tryb `physical` dopuszcza tylko te urządzenia. Microsoft Basic Render Driver i zdalne pulpity zwykle nie udostępniają Vulkan.

## Budowa

Polecenia uruchamiaj w PowerShell, w katalogu głównym repozytorium. `ridk enable` dodaje do `PATH` GCC i libclang z MSYS2 na czas bieżącej sesji:

```powershell
ridk enable
```

```powershell
bundle install
```

```powershell
cargo build --locked --workspace
```

```powershell
bundle exec rake compile
```

```powershell
bundle exec ruby -Ilib -e 'require "neural_ruby"; puts NeuralRuby::VERSION'
```

`rake compile` buduje rozszerzenie w profilu release i kopiuje je do `lib\neural_ruby\neural_ruby.so`. RubyInstaller używa rozszerzenia `.so` także dla bibliotek DLL. Ostatnie polecenie wypisuje `0.0.1` i nie wymaga GPU.

Pierwszy skrypt na karcie graficznej zapisz jako `add.rb`:

```ruby
require "neural_ruby"

gpu = NeuralRuby::Device.vulkan(index: 0)
p gpu
a = NeuralRuby.tensor([1.0, 2.0], dtype: :f32, device: gpu)
b = NeuralRuby.tensor([3.0, 4.0], dtype: :f32, device: gpu)
p (a + b).to_a # [4.0, 6.0]
```

```powershell
bundle exec ruby -Ilib add.rb
```

## Testy

Testy wymagające urządzenia są pomijane, gdy `NEURALRUBY_VULKAN_MODE` nie jest ustawione. Test Rust rozszerzenia osadza MRI w procesie i wymaga, aby katalog `bin` Ruby był w `PATH`, co zapewnia instalator.

```powershell
$env:NEURALRUBY_VULKAN_MODE = "physical"
```

```powershell
cargo fmt --all -- --check
```

```powershell
cargo clippy --locked --workspace --all-targets -- -D warnings
```

```powershell
cargo test --locked --workspace
```

```powershell
bundle exec rubocop
```

```powershell
bundle exec rake test
```

```powershell
bundle exec cucumber --tags '@physical_gpu'
```

```powershell
bundle exec cucumber --tags 'not @physical_gpu'
```

Raporty wydania z testami na GPU i pełnym benchmarkiem tworzy zadanie, które zapisuje je w `tmp\physical-validation`. Wymaga `vulkaninfo` z Vulkan SDK w `PATH`:

```powershell
bundle exec rake physical_validation
```

### Programowy Vulkan

Na komputerze bez karty z Vulkan można użyć Lavapipe z nieoficjalnej dystrybucji Mesa dla Windows, na przykład [mesa-dist-win](https://github.com/pal1000/mesa-dist-win). Wskaż jej plik ICD i wybierz tryb `software`:

```powershell
$env:VK_DRIVER_FILES = "C:\mesa\x64\lvp_icd.x86_64.json"
$env:NEURALRUBY_VULKAN_MODE = "software"
```

Ścieżka zależy od miejsca rozpakowania archiwum. Wyniki wydajności z Lavapipe nie są porównywalne z wynikami GPU.

## Benchmark

```powershell
$env:NEURALRUBY_BENCH_MODE = "smoke"
cargo bench --locked -p neuralruby --bench vulkan
```

`smoke` wykonuje krótki przebieg. `full` (domyślny) mierzy 1 024, 65 536 i 1 048 576 elementów przez Rust i Ruby. Raport JSON trafia do `target\neuralruby-bench.json` albo do `$env:NEURALRUBY_BENCH_OUTPUT`. Pole `os` w raporcie jest puste, gdy w `PATH` nie ma polecenia `uname`. W takim przypadku dołącz do raportu wynik `[System.Environment]::OSVersion`.

## Shadery

Po zmianie pliku `.comp` wygeneruj SPIR-V przez `glslc` z Vulkan SDK i dołącz go do commita:

```powershell
bundle exec rake shaders
```

## Rozwiązywanie problemów

| Objaw | Przyczyna i rozwiązanie |
| --- | --- |
| `Vulkan is unavailable: the Vulkan loader could not be loaded` | Brak `vulkan-1.dll`. Zainstaluj lub zaktualizuj sterownik karty albo Vulkan Runtime z Vulkan SDK. |
| `no physical Vulkan compute device was found` | Sterownik nie udostępnia Vulkan, np. w sesji zdalnego pulpitu lub maszynie wirtualnej. Sprawdź `vulkaninfo --summary`. |
| `Unable to find libclang` podczas `rake compile` | Zainstaluj `mingw-w64-ucrt-x86_64-clang` i uruchom `ridk enable` w tej samej sesji albo ustaw `LIBCLANG_PATH` na `C:\Ruby33-x64\msys64\ucrt64\bin`. |
| Błędy linkera `undefined reference to rb_...` lub `link.exe` | Aktywny jest toolchain MSVC. Uruchom `rustup default stable-x86_64-pc-windows-gnu` i zbuduj ponownie. |
| `cannot load such file -- neural_ruby/neural_ruby` | Rozszerzenie nie jest zbudowane. Uruchom `bundle exec rake compile`. |
| `cargo test` kończy się `STATUS_DLL_NOT_FOUND` | Katalog `bin` Ruby nie jest w `PATH`, więc proces testu nie znajduje biblioteki DLL Ruby. |

## English summary

Install RubyInstaller Ruby+Devkit 3.3+ (x64, UCRT), run `ridk install` and add `mingw-w64-ucrt-x86_64-clang` with `ridk exec pacman`. Install Rust and make `stable-x86_64-pc-windows-gnu` the default toolchain, because RubyInstaller's `x64-mingw-ucrt` platform links against the GNU target. A GPU driver with Vulkan 1.2 provides `vulkan-1.dll`; the Vulkan SDK adds `vulkaninfo` and `glslc`. In a PowerShell session, run `ridk enable`, `bundle install`, `cargo build --locked --workspace` and `bundle exec rake compile`, then set `NEURALRUBY_VULKAN_MODE=physical` to run the tests on the GPU. The Windows path has no CI run yet. Please report differences in GitHub Issues.
