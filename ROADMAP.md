# Roadmapa NeuralRuby

Wszystkie wydania opisane poniżej są planowane. Rust jest głównym językiem projektu. Publiczny crate `neuralruby` udostępni API Rust, a gem `neural_ruby` udostępni API skryptowe Ruby przez rozszerzenie natywne. Biblioteka nie wymaga Pythona ani PyTorch w środowisku użytkownika. Źródła PyTorch służą do ustalania zakresu, porównywania semantyki i przygotowania wektorów testowych. [Katalog PyTorch](docs/pytorch-inventory.md)

## Architektura i wykonanie na GPU

| Warstwa | Kontrakt |
| --- | --- |
| Rust API | `Device`, `Tensor`, `DType`, `Error` i operacje zwracające `Result`; konstruktory sprawdzają typ, rozmiar, kształt i zgodność urządzeń. |
| Ruby API | `NeuralRuby::Device`, `NeuralRuby::Tensor` i skrypty użytkownika; `magnus` i `rb-sys` wiążą MRI Ruby z Rust i tłumaczą błędy na wyjątki Ruby. Gem i crate korzystają z tych samych uchwytów urządzeń i tensorów. |
| Vulkan | `ash`, kolejka compute, bufory urządzenia, GLSL kompilowany do SPIR-V, potoki compute, synchronizacja i udokumentowane transfery. Rejestrowanie poleceń, alokacja i walidacja odbywają się w Rust. |
| Testy i dokumentacja | Cargo dla jednostkowych testów Rust, Minitest dla Ruby, Cucumber Ruby dla scenariuszy przekrojowych, RuboCop dla kodu Ruby. Dokumentacja API Rust w rustdoc, poradniki, przykłady i informacje o wydaniach po polsku i angielsku. |

Przepływ `skrypt.rb → gem → rozszerzenie Rust → rdzeń Rust → Vulkan Compute → GPU` zaczyna się od jawnej selekcji fizycznego urządzenia Vulkan. Programowa implementacja Vulkan może obsługiwać testy integracyjne w CI i ma oddzielny profil testów. W profilu użytkownika brak wymaganej karty lub funkcji kończy się błędem urządzenia. Po wysłaniu operacji GPU przechowuje tensory na urządzeniu do jawnego odczytu, takiego jak `to_a`. Karta oraz wymagane funkcje są sprawdzane przed utworzeniem potoku. Granica natywna zarządza czasem życia uchwytów i nie przepuszcza paniki Rust przez ABI Ruby.

Zakładana baza to Linux x86_64, MRI Ruby 3.3+, Rust stable, Vulkan 1.2 i `f32`. Przy wyborze rozmiaru grup roboczych uwzględniamy limity urządzenia. Pamięć host–GPU przechodzi przez bufory transferowe, a bariery obejmują zapis i odczyt między zależnymi poleceniami. Wczesne etapy dopuszczają synchroniczne wywołania. Kolejkowanie i grupowanie poleceń przyjdzie w `0.6.0`. [Vulkan Compute](https://docs.vulkan.org/guide/latest/compute_shaders.html) · [rb-sys](https://github.com/oxidize-rb/rb-sys)

## Wydania i kryteria odbioru

| Wersja | Zakres | Kryterium odbioru |
| --- | --- | --- |
| **0.0.1** | Cargo, gem i natywne rozszerzenie, `Device.vulkan`, ciągłe tensory 1D `f32`, upload, `add`, odczyt i błędy urządzenia. | Rust i Ruby wykonują dodawanie na fizycznym GPU. Test porównuje wynik z wektorem referencyjnym i sprawdza klasę błędu bez karty. |
| **0.0.2** | Kształty wielowymiarowe, `numel`, tworzenie `zeros/ones`, `reshape`, `transpose`, broadcast, `sub/mul/div`. | Te same przykłady kształtów przechodzą przez oba API. Niezgodne wymiary, dane i urządzenia zwracają jawne błędy. |
| **0.0.3** | `sum/mean/amax`, `matmul` dla macierzy 2D, potoki redukcji i obsługa ogonów grup roboczych. | Macierze niekwadratowe i redukcje danych o niepełnej grupie odpowiadają referencji w ustalonej tolerancji. |
| **0.1.0** | ReLU, sigmoid, tanh, softmax, log-softmax, `linear`, MSE i cross-entropy, publiczne API inferencji MLP. | Ten sam model i dane dają zgodne logity i stratę z Rust, Ruby oraz referencji. Softmax pozostaje skończony dla dużych skończonych logitów. |
| **0.2.0** | Różniczkowanie wsteczne dla operacji MLP, `backward`, `grad`, `detach`, sumowanie gradientów broadcastu i zarządzanie grafem. | Gradienty zgadzają się z różnicą skończoną poza punktami nieróżniczkowalnymi oraz z PyTorch na ustalonych danych. |
| **0.3.0** | `SGD`, `AdamW`, powtarzalne inicjalizacje i iteracja mini-batch. | Mała sieć uczy się na stałym zbiorze. Kroki optymalizatora są porównywane z wartościami referencyjnymi, a losowania odtwarzają się na tej samej konfiguracji. |
| **0.4.0** | `conv2d`, `max_pool2d`, `avg_pool2d`, BatchNorm, tryby `train/eval` i checkpoint zawierający parametry, stan optymalizatora i wersję formatu. | Wznowienie treningu odtwarza kolejny krok na tej samej konfiguracji. Wyniki CNN obejmują padding i stride. |
| **0.5.0** | Inferencja Transformera w `f32`. Embeddingi, kodowanie pozycji, LayerNorm, wielogłowicowe self-attention, łącza resztkowe, sieć feed-forward oraz grupowe mnożenie macierzy. Blok enkodera i blok dekodera przyczynowego. | Wyniki zgadzają się z referencją dla masek paddingu, masek przyczynowych i całkowicie zamaskowanych wierszy. Zmiana przyszłego tokena nie wpływa na wcześniejsze logity dekodera. |
| **0.6.0** | Autograd dla wszystkich operatorów dekodera. Trening małego modelu językowego z cross-entropy i AdamW. Ponowne użycie buforów, grupowanie poleceń, kafelkowanie i pomiary GPU. Opcjonalne `f16` z akumulacją `f32`. | Gradienty uwagi, LayerNorm i embeddingów przechodzą porównanie z PyTorch. Dekoder przechodzi pełny krok treningu na Vulkanie. Raport mierzy oddzielnie transfery, obliczenia GPU i czas całego wywołania. |
| **0.7.0** | Cross-attention i trening Transformer encoder–decoder. Stabilizacja checkpointów, druga rodzina GPU, macierz sterowników, paczki testowe crate/gem, pakiety `.AppImage` i `.exe` oraz przykłady PL/EN. | Trening sekwencja–sekwencja przechodzi od wejścia do aktualizacji parametrów. Oba pakiety aplikacji uruchamiają przykładowy skrypt Ruby przez Vulkan na docelowych systemach. |
| **1.0.0** | Stabilne API Autograd i Transformer w Rust i Ruby. Trening oraz inferencja w `f32` na Vulkanie, wersjonowane checkpointy, wydania crate/gem i stabilne pakiety aplikacji. | Przechodzą bramki wydania Autograd i Transformer opisane poniżej, testy jednostkowe i BDD, RuboCop, testy pakietów oraz testy na fizycznych GPU z dwóch rodzin. |

## Autograd i Transformer w 1.0.0

| Obszar | Kontrakt wersji 1.0 |
| --- | --- |
| Autograd | Różniczkowanie wsteczne pierwszego rzędu dla operatorów używanych w modelach. Rust i Ruby udostępniają `requires_grad`, `backward`, `grad`, `detach` i tryb bez śledzenia gradientów. `backward` przyjmuje jawny gradient początkowy dla wyniku nieskalarnego. API opisuje akumulację, zerowanie gradientów, czas życia grafu i błędy dla operacji bez gradientu. |
| Transformer | Enkoder, dekoder przyczynowy i model encoder–decoder z cross-attention. Konfiguracja obejmuje liczbę warstw i głów, szerokość modelu oraz FFN. API udostępnia maski paddingu i przyczynowe, tryby `train/eval`, dropout i kodowanie pozycji. Kontrakt określa kształty wejść, konwencję masek oraz zachowanie całkowicie zamaskowanych wierszy. |
| Trening na Vulkanie | Obliczenia forward, backward i aktualizacje AdamW wykonują się na GPU. Dla małych, ustalonych przypadków testy porównują logity, stratę, gradienty parametrów i aktualizację wag z PyTorch w tolerancjach dla `f32`. Przypadki z dropout sprawdzają tryb ewaluacji oraz odtwarzanie stanu RNG w tej samej konfiguracji. |
| Bramki wydania | Z publicznego API Rust i ze skryptu Ruby można uruchomić inferencję enkodera, wytrenować mały dekoder tak, by strata spadła, i wykonać krok treningu encoder–decoder. Zapis i odczyt checkpointu odtwarzają kolejny krok na tej samej konfiguracji. Testy BDD i sprzętowe obejmują działanie na Linuxie i Windows oraz łącznie dwie rodziny GPU. |

## Benchmarki

Pierwszy pomiar powstanie wraz z działającym dodawaniem `f32` na Vulkanie w `0.0.1`. Zestaw rośnie z każdym etapem i zachowuje wcześniejsze przypadki, aby kolejne wydania dało się porównać na tym samym sprzęcie.

| Od wersji | Przypadek testowy | Raportowane metryki |
| --- | --- | --- |
| **0.0.1** | Dodawanie dwóch wektorów `f32` o długości 1 024, 65 536 i 1 048 576. Ten sam przypadek przez API Rust i skrypt Ruby. | Czas kernela, osobno upload i odczyt, czas całego wywołania, liczba elementów/s. |
| **0.0.3** | `sum` i `matmul` w `f32`. Macierze kwadratowe 256×256 i 1024×1024 oraz przypadek prostokątny 257×513 razy 513×129. | Latencja redukcji i matmul, FLOP/s dla matmul liczone jako $2MNK/t$ według tej samej konwencji w obu implementacjach. |
| **0.2.0** | Forward i backward MLP na ustalonej partii, z grafem budowanym na nowo dla każdej iteracji. | Czas forward i backward oraz szczyt pamięci dla procesu lub urządzenia, z oznaczeniem metody pomiaru. |
| **0.5.0** | Inferencja enkodera i dekodera przy długości sekwencji 32, 128 i 512. Ustalona konfiguracja modelu, wersja wag i batch size. | Latencja forward i tokeny wejściowe/s. |
| **0.6.0–0.7.0** | Pełny krok treningu dekodera i encoder–decoder oraz krótki trening na stałym zbiorze. Ustalone dane, wagi początkowe i konfiguracja AdamW. | Czasy forward, backward i aktualizacji wag, czas całego kroku, tokeny treningowe/s, szczyt pamięci, czas i liczba kroków do ustalonej wartości straty. |
| **1.0.0** | Pełny zestaw aplikacji i API w `f32` na wspieranych konfiguracjach Linux i Windows, łącznie na dwóch rodzinach GPU. | Raport wydania z wynikami i różnicą względem poprzedniego wydania dla porównywalnych konfiguracji. |

- **Pomiar.** Stałe wejścia i ziarna losowe, rozgrzewka poza pomiarem, osobny pomiar pierwszego uruchomienia, zapis liczby powtórzeń i raport mediany oraz p95. Czas całego wywołania obejmuje oczekiwanie na wynik. Czasy poleceń GPU pochodzą z zapytań timestamp na wspieranej kolejce Vulkan. Przy braku obsługi raport oznacza metrykę GPU jako niedostępną. [Zapytania timestamp Vulkan](https://docs.vulkan.org/spec/latest/chapters/queries.html#queries-timestamps)
- **Porównanie.** Najpierw sprawdzamy poprawność wyników. PyTorch `v2.9.0` służy jako przypięty punkt odniesienia. Dopasowujemy kształty, dtype, precyzję, zakres transferów i synchronizację. Zapisujemy użyty backend PyTorch oraz ustawienia precyzji. Wyniki CPU, programowego Vulkan i fizycznego GPU mają osobne punkty odniesienia. [Sposób pomiaru PyTorch](https://docs.pytorch.org/docs/2.9/benchmark_utils.html)
- **Historia wyników.** Przed publikacją wydania uruchamiamy pełny pomiar dla jego tagu przez workflow `Physical Vulkan validation`. Ten sam workflow może zmierzyć zatwierdzoną zmianę na `main`. Publiczne PR-y uruchamiają próbę działania benchmarku na programowym Vulkanie. Pomiar fizyczny zapisuje próbki JSON i konfigurację środowiska jako artefakty GitHub Actions. Raport wydania odsyła do przebiegu dla danego tagu.
- **Regresje.** Raport zapisuje commit, model GPU, sterownik, system, wersje Rust i Ruby, parametry modelu oraz konfigurację pomiaru. Porównanie dotyczy tej samej konfiguracji. Progi wydajności ustalimy po zmierzeniu naturalnego rozrzutu na danym runnerze. Podejrzany wynik powtarzamy, a potwierdzoną regresję opisujemy w GitHub Issues wraz z danymi i sposobem odtworzenia.

## Stosowana matematyka

| Wersja | Operacja i równanie | Istotne przypadki |
| --- | --- | --- |
| 0.0.1–0.0.2 | Rozmiar tensora to $N=\prod_i d_i$. Dodawanie daje $C_i=A_i+B_i$. Broadcast wyrównuje kształty od końca i dla wymiaru długości 1 używa indeksu 0. Dla ciągłego układu row-major przesunięcie to $\sum_i i_i s_i$, gdzie $s_i=\prod_{j>i}d_j$. | Sprawdzamy przepełnienie liczby elementów i bajtów. W 0.0.1 wejścia są niepuste i mają równą długość. W 0.0.2 obsługujemy skalary i wymiary zerowe. Łączenie wymiarów 0 i 1 daje 0. |
| 0.0.3 | $(AB)_{ij}=\sum_{k=0}^{K-1} A_{ik}B_{kj}$. Redukcja średniej to $\sum_i x_i/n$, suma zbioru pustego to 0. | `mean` pustego zbioru daje NaN dla `f32`, `amax` pustej osi zwraca błąd. Wątki na końcu grupy sprawdzają zakres, a porównania uwzględniają kolejność redukcji. |
| 0.1.0 | $\mathrm{ReLU}(x)=\max(0,x)$, $\sigma(x)=1/(1+e^{-x})$, $\tanh(x)=2\sigma(2x)-1$, $Y=XW^\top+b$. Dla $m=\max_i x_i$, $\log p_i=(x_i-m)-\log\sum_j e^{x_j-m}$ i $p_i=e^{\log p_i}$. MSE to $\sum_i(\hat y_i-y_i)^2/N$, a cross-entropy dla indeksów klas to $-\sum_n\log p_{n,y_n}/N$. | Softmax po wybranej osi, zakres etykiet cross-entropy i warianty redukcji. Testy NaN/Inf są dobierane osobno do kontraktu każdej operacji. |
| 0.2.0 | Wsteczna propagacja liczy iloczyny wektor–jakobian. Dla $C=AB$ i $G=\partial L/\partial C$ zachodzi $\partial L/\partial A=GB^\top$ i $\partial L/\partial B=A^\top G$. Weryfikacja numeryczna używa $(f(x+h)-f(x-h))/(2h)$. | Akumulacja wkładów z wielu ścieżek, sumowanie po osiach broadcastu, pochodna ReLU w 0 ustalona na 0. |
| 0.3.0 | SGD daje $\theta_t=\theta_{t-1}-\eta g_t$. Dla AdamW, $m_t=\beta_1m_{t-1}+(1-\beta_1)g_t$, $v_t=\beta_2v_{t-1}+(1-\beta_2)g_t^2$, $\hat m_t=m_t/(1-\beta_1^t)$, $\hat v_t=v_t/(1-\beta_2^t)$ oraz $\theta_t=(1-\eta\lambda)\theta_{t-1}-\eta\hat m_t/(\sqrt{\hat v_t}+\epsilon)$. | Krok $t$ zaczyna się od 1. AdamW stosuje odsprzęgnięty weight decay. |
| 0.4.0 | `conv2d` liczy korelację krzyżową. Dla jednej osi i paddingu symetrycznego długość wyjścia to $\lfloor (L+2p-d(k-1)-1)/s\rfloor+1$. BatchNorm i LayerNorm używają $\gamma(x-\mu)/\sqrt{\sigma^2+\epsilon}+\beta$ z własnymi osiami redukcji. | BatchNorm liczy statystyki batcha po osiach batch/przestrzeń i zapisuje statystyki bieżące według osobnego kontraktu. Dla pooling ustalamy jawnie sposób liczenia paddingu. |
| 0.5.0 | Attention daje $\mathrm{softmax}(QK^\top/\sqrt{d_k}+M)V$. Maska addytywna ustawia wykluczone logity na $-\infty$. LayerNorm redukuje końcowe osie cech. | Całkowicie zamaskowane wiersze mają oddzielną ścieżkę z zerowym wyjściem. Testujemy brak wpływu przyszłych tokenów w masce przyczynowej. |
| 0.6.0–0.7.0 | Dla $O=PV$ i $G=\partial L/\partial O$ gradienty wynoszą $\partial L/\partial V=P^\top G$ i $\partial L/\partial P=GV^\top$. Dla wiersza softmax $p$ i gradientu $g$ względem $p$, gradient logitów to $p\odot(g-p^\top g)$. Dla $S=QK^\top/\sqrt{d_k}$ i gradientu $H$ względem $S$ otrzymujemy $\partial L/\partial Q=HK/\sqrt{d_k}$ i $\partial L/\partial K=H^\top Q/\sqrt{d_k}$. | Pozycje wykluczone przez maskę i całkowicie zamaskowane wiersze mają zerowy gradient względem logitów. Gradient embeddingu sumuje wkłady wszystkich wystąpień tego samego identyfikatora. |
| 0.6.0–1.0.0 | Zgodność porównujemy przez $\lvert y-y_{ref}\rvert\le\mathrm{atol}+\mathrm{rtol}\lvert y_{ref}\rvert$. Domyślny punkt wyjścia dla małych testów `f32` to `atol=1e-6` i `rtol=1e-5`. | Tolerancje zależą od operacji, typu i wymiaru redukcji. NaN i Inf, kształty oraz typy są sprawdzane oddzielnie. |

## Szkic dokumentacji

| Rozdział | Treść |
| --- | --- |
| Instalacja i szybki start / Installation and quickstart | Sterownik i loader Vulkan, wymagania Rust/MRI, gem i crate, polecenie diagnostyczne, pierwszy tensor GPU, typowe błędy. |
| API Rust / Rust API | Typy, sygnatury i przykłady w rustdoc. Kontrakty pamięci, urządzeń i bezpieczeństwa na granicy `unsafe`. |
| Skrypty Ruby / Ruby scripting | `require "neural_ruby"`, wyjątki, tworzenie modelu, trening, odczyt tensora i wznowienie z checkpointu. |
| Autograd i Transformer / Autograd and Transformer | Śledzenie gradientów, cykl treningu, konfiguracja modeli i masek, przykłady inferencji i treningu w Rust i Ruby, testy zgodności z PyTorch. |
| Benchmarki / Benchmarks | Przypadki testowe, sposób uruchomienia, metryki, konfiguracje sprzętowe, porównanie z PyTorch i raporty wydań. |
| Operatory / Operators | Kształt wejść i wyjść, dtype, precyzja, urządzenia, matematyka, gradient, przykłady i odnośnik do źródła referencyjnego. |
| Testowanie i wkład / Testing and contributing | Formatowanie przez `cargo fmt`, lintowanie przez `cargo clippy`, testy Cargo, Minitest i Cucumber, RuboCop, profile CI oraz zgłaszanie przez GitHub Issues. [Polecenia lokalne](README.md#formatowanie-i-lintowanie-rust) |
| Wydania i zgodność / Releases and compatibility | Pobranie AppImage i EXE, weryfikacja SHA-256, uruchomienie skryptu, wymagania sterownika Vulkan, macierz platform, SemVer i migracje formatu checkpoint. |

## Szkielet BDD

Scenariusze zapisane w Gherkinie można przenieść do osobnych plików `features/*.feature`. Dane testowe mają sprawdzać wspólny kontrakt Rust i Ruby. Kroki integracyjne uruchamiają gem w oddzielnym procesie Ruby, by objąć ładowanie natywnego rozszerzenia i raportowanie błędów.

```gherkin
Feature: Tensor operations on a physical Vulkan GPU
  @v0_0_1 @physical_gpu
  Scenario: Add two tensors from a Ruby script
    Given a physical Vulkan compute device
    And two f32 tensors [1.0, 2.0] and [3.0, 4.0] resident on that device
    When the Ruby script adds the tensors and reads the result
    Then it receives [4.0, 6.0]
    And the trace records a Vulkan compute dispatch on that physical device

  @v0_0_1
  Scenario: Reject a device request in an environment without a physical GPU
    Given a test process whose Vulkan adapter discovery exposes no physical compute device
    When a Ruby script requests a Vulkan device
    Then it receives NeuralRuby::DeviceError

  @v0_0_2
  Scenario: Broadcast a row along the leading axis
    Given a 2 by 3 tensor [[1, 2, 3], [4, 5, 6]] and a row [10, 20, 30]
    When the row is added to the tensor
    Then the result has shape [2, 3] and values [[11, 22, 33], [14, 25, 36]]

  @v0_2_0
  Scenario: Accumulate a gradient from a shared tensor
    Given a scalar parameter x with value 3 and gradient tracking enabled
    When backpropagation runs on x * x + x
    Then the gradient of x is 7 within the declared tolerance

  @v0_4_0
  Scenario: Resume training from a checkpoint
    Given a checkpoint after a fixed number of AdamW training steps
    When an equivalent runtime restores it and trains one more batch
    Then its parameters and AdamW state match uninterrupted training

  @v1_0_0 @physical_gpu
  Scenario: Train a causal Transformer from Ruby
    Given a fixed tiny token corpus and a seeded f32 decoder on a physical Vulkan GPU
    When the Ruby script trains for a fixed number of AdamW steps
    Then the loss on the fixed corpus is below the initial loss
    And the first step matches the PyTorch logits, loss, gradients and updated weights within tolerance
    And the trace records forward, backward and optimizer dispatches on that GPU

  @v1_0_0 @physical_gpu
  Scenario: Train through encoder–decoder cross-attention
    Given a small f32 encoder–decoder with fixed weights and source padding
    When Rust runs a forward and backward pass on a physical Vulkan GPU
    Then the logits and parameter gradients match the PyTorch fixture within tolerance
    And perturbing a masked source token leaves the target logits unchanged within tolerance
```

| Scenariusz | Dany stan / akcja / wynik |
| --- | --- |
| Dodawanie | Dwa tensory na fizycznym GPU. Skrypt Ruby je dodaje. Wynik to `[4.0, 6.0]`, a ślad wykonania zawiera polecenie compute na tej karcie. |
| Brak karty | Funkcja wykrywania nie zwraca fizycznej karty. Skrypt żąda urządzenia. Otrzymuje `NeuralRuby::DeviceError`. |
| Broadcast | Macierz 2×3 i wiersz długości 3. Dodanie rozciąga wiersz wzdłuż pierwszej osi. |
| Gradient | Dla $x=3$ wywołujemy `backward` na $x^2+x$. Gradient wynosi 7. |
| Wznowienie | Zapisujemy stan AdamW. Po wczytaniu następny krok odtwarza parametry i stan treningu ciągłego. |
| Trening dekodera | Ruby uruchamia trening na fizycznej karcie. Strata na stałym zbiorze spada, a logity, gradienty i aktualizacja pierwszego kroku zgadzają się z PyTorch. |
| Cross-attention | Rust trenuje model encoder–decoder z maską źródła. Logity i gradienty zgadzają się z PyTorch, a zamaskowany token nie wpływa na logity docelowe. |

## GitHub Actions i GitHub Issues

- Workflow `CI` sprawdza dokumentację w pull requestach, po pushu na `main` i przy ręcznym uruchomieniu. Nowszy przebieg tego samego typu dla tego samego refu anuluje starszy. Gdy pojawi się główny `Cargo.toml`, CI uruchomi `cargo fmt`, Clippy i testy workspace. Gdy dostępny będzie także `Gemfile`, zbuduje rozszerzenie przez `bundle exec rake compile`, uruchomi RuboCop, `bundle exec rake test` i Cucumber bez scenariuszy `@physical_gpu`. Brak manifestu trafia do podsumowania CI jako pominięcie.
- Integracja na runnerze GitHub używa Mesa Lavapipe i ustawia `NEURALRUBY_VULKAN_MODE=software`. Wydanie wymaga oddzielnego przebiegu z `NEURALRUBY_VULKAN_MODE=physical`, udanym preflight `vulkaninfo` oraz scenariuszami `@physical_gpu`. Warstwa testów i benchmarków korzysta z tej zmiennej do jawnego wyboru polityki urządzeń. Porównania wydajności używają wyłącznie wyników z fizycznych GPU.
- Benchmark w pakiecie Cargo `neuralruby` ma cel `vulkan` z własnym harness, uruchamiany przez `cargo bench --locked -p neuralruby --bench vulkan`. Harness odczytuje `NEURALRUBY_BENCH_MODE` (`smoke` lub `full`) i zapisuje do `NEURALRUBY_BENCH_OUTPUT` obiekt JSON z niepustą tablicą `samples`. Tryb `smoke` używa krótkich przypadków bez progów wydajności. Pełny przebieg zapisuje pomiary i metadane sprzętu. `Cargo.lock` musi być częścią wersjonowanego workspace.
- W ustawieniach GitHub Actions zmienna `NEURALRUBY_GPU_RUNNER` wskazuje izolowany runner Linux z fizycznym GPU, sterownikiem Vulkan, `vulkaninfo`, `jq`, `rustup` i narzędziami do budowy rozszerzenia. Środowisko GitHub `physical-gpu` jest przeznaczone dla wdrożeń z `main` i może wymagać zatwierdzenia. Workflow przyjmuje ręczne uruchomienia z `main`, sprawdza pochodzenie tagu na zwykłym runnerze i przekazuje na GPU konkretny SHA. [Zasady bezpieczeństwa GitHub Actions](https://docs.github.com/en/actions/reference/security/secure-use)
- Jeden milestone GitHub Issues na wydanie. Jedno zadanie łączy semantykę, wzór, API obu języków, ograniczenia GPU oraz odbiór BDD. PR wskazuje zgłoszenie przez `Closes #NN`. [GitHub Issues](https://github.com/InzLukaszFuszara/NeuralRuby/issues)
- Pierwsze zgłoszenia: `[0.0.1] Udostępnij API Rust i natywne rozszerzenie Ruby`, `[0.0.1] Uruchom dodawanie f32 przez Vulkan Compute`, `[0.0.1] Uruchom testy Rust, Ruby i BDD w GitHub Actions`. Drugie zadanie korzysta z granicy API opisanej w pierwszym, a trzecie weryfikuje pełną ścieżkę.
- Wymagania runnera i uprawnień wynikają z [zaleceń bezpieczeństwa GitHub Actions](https://docs.github.com/en/actions/reference/security/secure-use).

## Pakiety aplikacji

GitHub Actions będzie budować artefakty na runnerach Linux i Windows z tego samego tagu wersji. Pakiet ma uruchamiać skrypty użytkownika w Ruby i dostarczać środowisko Ruby oraz natywne rozszerzenie Rust. Sterownik Vulkan zapewnia system użytkownika.

| Format | Kryterium odbioru na docelowym systemie |
| --- | --- |
| `.AppImage` | Na wspieranej dystrybucji Linux x86_64 plik uruchamia się po nadaniu prawa wykonywania, ładuje rozszerzenie i wykonuje przykładowy skrypt. |
| `.exe` | Na wspieranym Windows x86_64 plik uruchamia się, ładuje rozszerzenie i wykonuje ten sam przykładowy skrypt. |

Test pakietu będzie uruchamiany bez osobnej instalacji Ruby lub Rust. Test na fizycznym GPU sprawdzi wynik dodawania dwóch tensorów `f32` na obu systemach. Po przejściu wymaganych testów GitHub Actions dołączy oba pliki i sumy SHA-256 do wydania. Wersja `0.7.0` będzie wydaniem testowym, a `1.0.0` pierwszym stabilnym. [GitHub Releases](https://github.com/InzLukaszFuszara/NeuralRuby/releases)

## English roadmap

| Release | Scope and acceptance |
| --- | --- |
| **0.0.1** | Public Rust API, native Ruby gem, Vulkan device selection and 1D `f32` addition. The same calculation runs through both APIs on a physical GPU. |
| **0.0.2** | Tensor shapes, reshape, transpose, broadcasting and pointwise arithmetic. Both APIs reject invalid inputs consistently. |
| **0.0.3** | Axis reductions and 2D matrix multiplication. Edge cases cover non-square matrices, empty reductions and incomplete workgroups. |
| **0.1.0** | Activations, linear layer, stable softmax, MSE and cross-entropy. Rust and Ruby MLP inference match fixed reference data. |
| **0.2.0** | Reverse-mode autograd, broadcast reduction and gradient accumulation. Analytic gradients agree with finite differences and PyTorch fixtures. |
| **0.3.0** | SGD, AdamW, seeded initialization and mini-batches. A small end-to-end training run and optimizer reference steps pass. |
| **0.4.0** | Convolution, pooling, BatchNorm and checkpoints. Restored training reproduces the next step on the same configuration. |
| **0.5.0** | Transformer inference with encoder blocks, causal decoder blocks, positional information and multi-head attention. Tests cover padding, causal and fully masked rows. |
| **0.6.0** | Autograd for the causal decoder and language-model training on Vulkan. Test gradients against PyTorch. Reuse buffers and pipelines, batch dispatches and measure GPU time. |
| **0.7.0** | Cross-attention and encoder–decoder training. Second GPU family, preview Linux AppImage and Windows EXE, test crate/gem packages and bilingual migration guides. |
| **1.0.0** | Stable Transformer and first-order Autograd APIs in Rust and Ruby. Vulkan `f32` inference and training, versioned checkpoints, crate/gem releases and stable application downloads. |

Version 1.0 requires encoder inference, causal decoder training and an encoder–decoder training step through both public APIs. The tests compare the forward pass, gradients and optimizer updates against PyTorch, verify checkpoint resumption and cover physical GPUs on Linux and Windows.

Benchmarks start in `0.0.1` with Vulkan tensor addition and expand to matrix operations, Autograd, Transformer inference and end-to-end training. Release runs will report kernel, transfer and end-to-end times, throughput, memory use and comparison against a pinned PyTorch version. GitHub Actions will retain raw samples and release summaries, with hardware and software configurations recorded for reproducibility.

GitHub Actions will build the Linux x86_64 AppImage and Windows x86_64 EXE from the same version tag. Both packages will bundle Ruby and the native Rust extension and will rely on the system Vulkan driver. Each package must run the same Ruby example on a physical GPU before both artifacts and their SHA-256 checksums are published. [GitHub Releases](https://github.com/InzLukaszFuszara/NeuralRuby/releases)

The mathematics table defines indexing, reduction, activation, gradient, optimization, convolution and attention formulas. The documentation covers installation, Rust and Ruby APIs, operator contracts, contributing and compatibility. With the implementation in place, CI checks Rust formatting and runs Clippy, Rust and Ruby unit tests, RuboCop, Cucumber and the software Vulkan benchmark smoke test. Physical GPU BDD and full benchmarks run in the separate workflow from `main`. Every implementation issue should name its milestone, Rust/Ruby behavior, device limits and BDD acceptance criteria.
