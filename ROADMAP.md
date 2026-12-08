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
| **0.0.2** | Kształty wielowymiarowe, `numel`, tworzenie `zeros/ones`, `reshape`, `transpose`, broadcast, `sub/mul/div`. Dla RL: `stack`, `concat`, `exp`, `log`, `clamp`, `minimum/maximum` i `to_f`. | Te same przykłady kształtów przechodzą przez oba API. Niezgodne wymiary, dane i urządzenia zwracają jawne błędy. |
| **0.0.3** | `sum/mean/amax`, `matmul` dla macierzy 2D, potoki redukcji i obsługa ogonów grup roboczych. `argmax` i `gather` z indeksami `:i32`. | Macierze niekwadratowe i redukcje danych o niepełnej grupie odpowiadają referencji w ustalonej tolerancji. |
| **0.1.0** | ReLU, sigmoid, tanh, softmax, log-softmax, `linear`, MSE, Huber i cross-entropy, publiczne API inferencji MLP (`NN::MLP`). | Ten sam model i dane dają zgodne logity i stratę z Rust, Ruby oraz referencji. Softmax pozostaje skończony dla dużych skończonych logitów. |
| **0.2.0** | Różniczkowanie wsteczne dla operacji MLP, `backward`, `grad`, `detach`, `no_grad`, sumowanie gradientów broadcastu i zarządzanie grafem. | Gradienty zgadzają się z różnicą skończoną poza punktami nieróżniczkowalnymi oraz z PyTorch na ustalonych danych. |
| **0.3.0** | `SGD`, `AdamW`, powtarzalne inicjalizacje i iteracja mini-batch. `Generator`, `multinomial`, przycinanie normy gradientów oraz kopiowanie i uśrednianie parametrów modeli dla RLearningRuby. | Mała sieć uczy się na stałym zbiorze. Kroki optymalizatora są porównywane z wartościami referencyjnymi, a losowania odtwarzają się na tej samej konfiguracji. |
| **0.4.0** | `conv2d`, `max_pool2d`, `avg_pool2d`, BatchNorm, tryby `train/eval` i checkpoint zawierający parametry, stan optymalizatora i wersję formatu. Odczyt i zapis Safetensors. Checkpoint NeuralRuby używa kontenera Safetensors. | Wznowienie treningu odtwarza kolejny krok na tej samej konfiguracji. Wyniki CNN obejmują padding i stride. Pliki Safetensors zapisane przez NeuralRuby czyta biblioteka referencyjna, a pliki referencyjne wczytują się bitowo zgodnie. |
| **0.5.0** | Inferencja Transformera w `f32`. Embeddingi, kodowanie pozycji, LayerNorm, wielogłowicowe self-attention, łącza resztkowe, sieć feed-forward oraz grupowe mnożenie macierzy. Blok enkodera i blok dekodera przyczynowego. Import modeli ONNX do inferencji dla obsługiwanych operatorów. | Wyniki zgadzają się z referencją dla masek paddingu, masek przyczynowych i całkowicie zamaskowanych wierszy. Zmiana przyszłego tokena nie wpływa na wcześniejsze logity dekodera. MLP, CNN i enkoder wyeksportowane z PyTorch do ONNX dają wyniki zgodne z ONNX Runtime. |
| **0.6.0** | Autograd dla wszystkich operatorów dekodera. Trening małego modelu językowego z cross-entropy i AdamW. Ponowne użycie buforów, grupowanie poleceń, kafelkowanie i pomiary GPU. Opcjonalne `f16` z akumulacją `f32`. Odczyt i zapis GGUF z tensorami `F32`, `F16`, `BF16` i kwantyzacją blokową `Q8_0`, `Q4_0`, `Q4_1`. | Gradienty uwagi, LayerNorm i embeddingów przechodzą porównanie z PyTorch. Dekoder przechodzi pełny krok treningu na Vulkanie. Raport mierzy oddzielnie transfery, obliczenia GPU i czas całego wywołania. Dekoder zapisany do GGUF i wczytany ponownie daje te same logity, a dekwantyzacja zgadza się z pakietem `gguf`. |
| **0.7.0** | Cross-attention i trening Transformer encoder–decoder. Eksport modeli NeuralRuby do ONNX. Stabilizacja checkpointów, druga rodzina GPU, macierz sterowników, paczki testowe crate/gem, pakiety `.AppImage` i `.exe` oraz przykłady PL/EN. | Trening sekwencja–sekwencja przechodzi od wejścia do aktualizacji parametrów. Oba pakiety aplikacji uruchamiają przykładowy skrypt Ruby przez Vulkan na docelowych systemach. Wyeksportowane MLP, CNN, enkoder, dekoder i model encoder–decoder przechodzą `onnx.checker` i dają w ONNX Runtime wyniki zgodne z NeuralRuby. |
| **1.0.0** | Stabilne API Autograd i Transformer w Rust i Ruby. Trening oraz inferencja w `f32` na Vulkanie, wersjonowane checkpointy, stabilny odczyt i zapis ONNX, Safetensors i GGUF, wydania crate/gem i stabilne pakiety aplikacji. | Przechodzą bramki wydania Autograd i Transformer opisane poniżej, testy jednostkowe i BDD, RuboCop, testy pakietów oraz testy na fizycznych GPU z dwóch rodzin. |

## Autograd i Transformer w 1.0.0

| Obszar | Kontrakt wersji 1.0 |
| --- | --- |
| Autograd | Różniczkowanie wsteczne pierwszego rzędu dla operatorów używanych w modelach. Rust i Ruby udostępniają `requires_grad`, `backward`, `grad`, `detach` i tryb bez śledzenia gradientów. `backward` przyjmuje jawny gradient początkowy dla wyniku nieskalarnego. API opisuje akumulację, zerowanie gradientów, czas życia grafu i błędy dla operacji bez gradientu. |
| Transformer | Enkoder, dekoder przyczynowy i model encoder–decoder z cross-attention. Konfiguracja obejmuje liczbę warstw i głów, szerokość modelu oraz FFN. API udostępnia maski paddingu i przyczynowe, tryby `train/eval`, dropout i kodowanie pozycji. Kontrakt określa kształty wejść, konwencję masek oraz zachowanie całkowicie zamaskowanych wierszy. |
| Trening na Vulkanie | Obliczenia forward, backward i aktualizacje AdamW wykonują się na GPU. Dla małych, ustalonych przypadków testy porównują logity, stratę, gradienty parametrów i aktualizację wag z PyTorch w tolerancjach dla `f32`. Przypadki z dropout sprawdzają tryb ewaluacji oraz odtwarzanie stanu RNG w tej samej konfiguracji. |
| Formaty modeli | Odczyt i zapis Safetensors i GGUF oraz import i eksport ONNX w zakresie opisanym w sekcji formatów. Formaty mają te same nazwy tensorów i konwencje kształtów w Rust i Ruby. Pliki z niepoprawnymi przesunięciami, rozmiarami, typami lub nieobsługiwanymi operatorami kończą się błędem formatu przed alokacją na GPU. |
| Bramki wydania | Z publicznego API Rust i ze skryptu Ruby można uruchomić inferencję enkodera, wytrenować mały dekoder tak, by strata spadła, i wykonać krok treningu encoder–decoder. Zapis i odczyt checkpointu odtwarzają kolejny krok na tej samej konfiguracji. Model wyeksportowany do ONNX i wczytany ponownie oraz dekoder zapisany do GGUF dają te same logity w ustalonej tolerancji. Testy BDD i sprzętowe obejmują działanie na Linuxie i Windows oraz łącznie dwie rodziny GPU. |

## Formaty modeli: ONNX, Safetensors i GGUF

NeuralRuby czyta i zapisuje modele w trzech otwartych formatach bez Pythona i PyTorch w środowisku użytkownika. Parsery są napisane w Rust i dostępne w Ruby przez to samo rozszerzenie natywne. Pakiety Python `safetensors`, `onnx`, ONNX Runtime i `gguf` z llama.cpp służą wyłącznie do przygotowania plików testowych i wyników referencyjnych w CI.

| Format | Wersja | Odczyt | Zapis | Typy danych | Zakres |
| --- | --- | --- | --- | --- | --- |
| Safetensors | **0.4.0** | Nagłówek JSON, metadane `__metadata__` i tensory. Plik jest mapowany do pamięci, a wybrane tensory trafiają na GPU przez bufory transferowe. | Tensory z nazwami, kształtami i metadanymi tekstowymi. | Odczyt `F32`, `F16`, `BF16` z konwersją do `f32`, od `0.6.0` także do `f16`. Zapis `F32`, od `0.6.0` także `F16`. | Parametry modeli i checkpoint NeuralRuby. Typy całkowite są odczytywane tylko dla tensorów pomocniczych, np. identyfikatorów tokenów. |
| ONNX | **0.5.0** import, **0.7.0** eksport | Graf `ModelProto` z domeny `ai.onnx` w opsetach 17–21, inicjalizatory wbudowane i zewnętrzne (`external_data`). Podgrafy kształtu o stałych wartościach są zwijane przy wczytaniu. | Graf w opsecie 17 z wagami jako inicjalizatorami i nazwanymi wymiarami dynamicznymi dla batcha i długości sekwencji. | `FLOAT`, `FLOAT16` i `BFLOAT16` z konwersją do `f32`, `INT64` i `INT32` dla indeksów i kształtów, `BOOL` dla masek. | Inferencja MLP, CNN i Transformerów zbudowanych z operatorów z listy poniżej. Grafy treningowe ONNX nie są obsługiwane. |
| GGUF | **0.6.0** | Nagłówek w wersji 3, metadane klucz–wartość, opisy tensorów i dane wyrównane do `general.alignment`. | Tensory i metadane, w tym `general.architecture = "neuralruby"` i hiperparametry modelu NeuralRuby. | Odczyt `F32`, `F16`, `BF16`, `Q8_0`, `Q4_0`, `Q4_1` z dekwantyzacją do `f32`. Zapis `F32`, `F16` i `Q8_0`. | Wagi modeli NeuralRuby i dowolne tensory z metadanymi. Uruchamianie zewnętrznych architektur z GGUF wymaga dodatkowych operatorów i jest zakresem do oceny. |

- **API.** Rust udostępnia moduły `neuralruby::io::{safetensors, onnx, gguf}`. Ruby udostępnia `NeuralRuby::Safetensors.load/save`, `NeuralRuby::ONNX.load/export` i `NeuralRuby::GGUF.load/save`. Odczyt przyjmuje urządzenie docelowe i opcjonalną listę nazw tensorów. Błędy formatu zwracają w Rust `Error::Format` z nazwą pliku, przesunięciem i opisem, a w Ruby `NeuralRuby::FormatError`. [Inwentarz API](docs/ruby-api-inventory.md#formaty-plików--file-formats)
- **Checkpoint NeuralRuby.** Od `0.4.0` checkpoint jest plikiem Safetensors. Parametry mają nazwy modułów, np. `encoder.layers.0.attention.q_proj.weight`. Stan AdamW ma nazwy `optimizer.<parametr>.exp_avg` i `optimizer.<parametr>.exp_avg_sq`. Metadane zapisują `neuralruby.format_version`, krok $t$, hiperparametry optymalizatora, stan generatora Philox i pozycję w epoce. Dzięki temu checkpoint czytają też narzędzia Safetensors.
- **Operatory ONNX w imporcie `0.5.0`.** `Add`, `Sub`, `Mul`, `Div`, `MatMul`, `Gemm`, `Relu`, `Sigmoid`, `Tanh`, `Erf`, `Sqrt`, `Pow` ze stałym wykładnikiem, `Softmax`, `LogSoftmax`, `Conv`, `MaxPool`, `AveragePool`, `GlobalAveragePool`, `BatchNormalization`, `LayerNormalization`, `Gather` jako embedding, `Reshape`, `Transpose`, `Flatten`, `Squeeze`, `Unsqueeze`, `Concat`, `Slice`, `Expand`, `Where`, `Cast`, `Shape`, `Constant`, `Identity`, `Dropout` w trybie inferencji, `ReduceSum`, `ReduceMean` i `ReduceMax`. Lista rośnie razem z operatorami NeuralRuby. Rozpoznane wzorce GELU i uwagi mogą korzystać z połączonych kerneli, jeśli dają wynik w tej samej tolerancji.
- **Eksport ONNX w `0.7.0`.** Moduły NeuralRuby eksportują się do standardowych operatorów opsetu 17. Uwaga eksportuje się jako `MatMul`, `Div`, `Add`, `Softmax` i `MatMul`, a całkowicie zamaskowane wiersze są obsłużone jawnie przez `Where`. Eksport wymaga trybu `eval`, więc dropout staje się `Identity`.
- **Bezpieczeństwo.** Pliki modeli są traktowane jako niezaufane dane i żaden format nie wykonuje kodu. Przed alokacją na GPU parser sprawdza rozmiary nagłówków, liczby elementów, przepełnienia mnożeń, zakresy przesunięć, nakładanie się danych tensorów, wyrównanie i znane typy. Nagłówek Safetensors ma limit 100 MB. Ścieżki zewnętrznych danych ONNX muszą być względne i leżeć w katalogu modelu, bez `..` i bez dowiązań wychodzących poza ten katalog. Testy obejmują pliki obcięte, z nadmiarowymi bajtami, z nakładającymi się zakresami i z fałszywymi długościami.
- **Referencje.** Pliki testowe powstają przez PyTorch `v2.9.0` (`torch.onnx.export` z opsetem 17), pakiet `safetensors`, pakiet `onnx` z `onnx.checker`, ONNX Runtime na CPU i pakiet `gguf` z llama.cpp. Generator plików przypina wersje tych pakietów, a wygenerowane pliki są przechowywane jako dane testowe.
- **Do oceny.** Uruchamianie zewnętrznych modeli językowych z GGUF, np. z rodziny Llama, wymaga RMSNorm, RoPE, SwiGLU i grouped-query attention. Do oceny pozostają też kwantyzacje K (`Q4_K`, `Q6_K` i pokrewne), obliczenia bezpośrednio na danych skwantyzowanych, tokenizery zapisane w GGUF, operatory ONNX spoza listy i eksport ONNX w opsetach nowszych niż 17.

## Współpraca z RoboticRuby i RLearningRuby

NeuralRuby jest jednym z trzech gemów, które skrypt użytkownika ładuje w jednym procesie MRI Ruby. [RoboticRuby](https://github.com/InzLukaszFuszara/RoboticRuby) dostarcza symulację, MuJoCo, komunikację DDS i interfejsy sprzętu. [RLearningRuby](https://github.com/InzLukaszFuszara/RLearningRuby) dostarcza uczenie ze wzmocnieniem. NeuralRuby dostarcza im tensory, urządzenia Vulkan, warstwy, autograd i optymalizatory przez publiczne API Rust i Ruby. Wymagania pochodzą z [planu gemów RoboticRuby](https://github.com/InzLukaszFuszara/RoboticRuby/blob/main/ROADMAP.md#ruby-gem-and-application-packages--gem-ruby-i-pakiety-aplikacji) i [kontraktu integracji RLearningRuby](https://github.com/InzLukaszFuszara/RLearningRuby/blob/main/ROADMAP.md#integration-contract).

| Gem | Odpowiada za | Nie odpowiada za |
| --- | --- | --- |
| `neural_ruby` | Tensory, typy, kształty, urządzenia i transfery Vulkan, operatory, warstwy, autograd, optymalizatory, generator losowy, checkpointy i formaty modeli. | Środowiska, nagrody, bufory doświadczeń, algorytmy RL, symulację i sprzęt. |
| `rlearning_ruby` | Środowiska RL, przejścia i epizody, bufory doświadczeń, zwroty, cele TD, przewagi, rozkłady polityk, pętle treningu i ewaluacji agentów. | Własne kernele tensorowe i bezpośrednie wywołania MuJoCo. Sieci i gradienty liczy przez NeuralRuby. |
| `robotic_ruby` | Świat symulacji w trybach idealnym i fizycznym, MuJoCo, stan robota w jednostkach SI, DDS, urządzenia, telemetria i bezpieczeństwo ruchu. | Sieci neuronowe i uczenie. Polityka dostaje obserwacje i zwraca komendy przez skrypt. |

### Zasady wspólnego procesu

- **Niezależne ładowanie.** `require 'neural_ruby'` nie ładuje pozostałych gemów i nie zależy od nich. Kolejność `require` nie zmienia zachowania. NeuralRuby nie dopisuje metod do klas innych gemów ani do klas Ruby. Cały kod mieszka w przestrzeni `NeuralRuby`, a rozszerzenie natywne ma własną nazwę biblioteki, więc nie koliduje z `robotic_ruby_native` ani `rlearning_ruby`.
- **Wymiana danych przez publiczne API Ruby.** Każde rozszerzenie linkuje własną kopię kodu Rust, więc obiekty jednego rozszerzenia nie trafiają bezpośrednio do kodu Rust drugiego. RLearningRuby przekazuje tensory przez metody `NeuralRuby` w Ruby albo, w Rust, zależy od crate'a `neuralruby` w tej samej wersji. Współdzielenie buforów GPU bez kopiowania wymaga stabilnego, wersjonowanego interfejsu C i ma status „Do oceny” w `0.6.0`.
- **Stan i jednostki.** NeuralRuby nie zna jednostek fizycznych. Skrypt mapuje stan RoboticRuby, np. `{time_s:, height_m:, velocity_m_s:}`, na tablicę liczb w ustalonej kolejności. `NeuralRuby.tensor` odrzuca `Hash` błędem `TypeError`, bo kolejność kluczy nie określa układu cech. Komendę dla `RoboticRuby::World#step` skrypt odczytuje jawnie przez `Tensor#to_f`, `Tensor#to_i` albo `Tensor#to_a`.
- **Transfery.** Każdy odczyt na hoście i każdy upload jest jawny i liczony w `Device#stats`. RLearningRuby raportuje te liczby w swoich benchmarkach adaptera.
- **Błędy.** Wszystkie błędy NeuralRuby dziedziczą po `NeuralRuby::Error < StandardError`: `DeviceError`, `ShapeError`, od `0.4.0` `FormatError`. Gemy współpracujące nie tłumaczą ich na własne klasy. Jeśli opakowują błąd, zachowują go jako `cause`.
- **Wątki.** Metody NeuralRuby można wywoływać z dowolnego wątku Ruby. Urządzenie serializuje wysyłanie poleceń. Od `0.6.0` oczekiwanie na GPU zwalnia GVL, żeby wątki sterowania i DDS RoboticRuby działały w trakcie obliczeń. Ractory nie są obsługiwane do czasu osobnej oceny.
- **Powtarzalność.** Losowość pochodzi wyłącznie z jawnego `NeuralRuby::Generator` (Philox). Stan generatora można odczytać i odtworzyć, a RLearningRuby zapisuje go w swoim checkpoincie razem ze stanem bufora. Ten sam skrypt, ziarno, wersje gemów i urządzenie dają ten sam przebieg.
- **Wersje.** `NeuralRuby::VERSION` stosuje SemVer, a przed `1.0.0` wydanie minor może zmienić API. Notatki wydania wymieniają przetestowane wersje RoboticRuby i RLearningRuby. Od `0.0.2` CI NeuralRuby buduje przypięte wersje obu gemów i uruchamia wspólny skrypt na Mesa Lavapipe.

### API według wydań

| Wersja | API NeuralRuby | Zastosowanie w RLearningRuby i RoboticRuby |
| --- | --- | --- |
| **0.0.1** (gotowe) | `Device.vulkan(index:, mode:)`, `NeuralRuby.tensor(values, dtype: :f32, device:)`, `Tensor#to_a`, `#shape`, `#numel`, `#dtype`, `#device`, `#+`, `Device#stats`, `DeviceError`, `ShapeError`. | `RLearningRuby.discounted_tensor_returns` odczytuje wektor nagród i wysyła wynik na to samo urządzenie. Skrypt łączy nagrody wyliczone ze stanu `RoboticRuby::World#step`. |
| **0.0.2** | Tensory 2D z zagnieżdżonych tablic, `zeros`, `ones`, `reshape`, `NeuralRuby.stack`, `NeuralRuby.concat`, `sub/mul/div`, `Tensor#-@`, `exp`, `log`, `clamp(min:, max:)`, `minimum`, `maximum`, `Tensor#to_f` dla tensora jednoelementowego. | Partie obserwacji o kształcie `[batch, cechy]` dla adaptera partii w RLearningRuby `0.2.0`. Obcięcie ilorazu w PPO. Jedna komenda zwracana do `World#step`. |
| **0.0.3** | `sum`, `mean`, `amax` z `dim:`, `argmax(dim:)`, `gather(dim:, index:)` i typ indeksów `:i32` z `Tensor#to_i`. | Akcja zachłanna i wartość $Q(s_t,a_t)$ wybranej akcji w Q-learningu i DQN. Indeks akcji wybiera komendę z tablicy skryptu. |
| **0.1.0** | `NN.linear`, `NN.tanh`, `NN.log_softmax`, `NN.mse_loss`, `NN.huber_loss(delta:)`, model `NeuralRuby::NN::MLP.new(sizes, activation:, device:, generator:)` z `#call` i `#parameters`. | Sieć polityki i sieć Q w zbieraniu przebiegów. Strata Hubera dla DQN w RLearningRuby `0.3.0`. |
| **0.2.0** | `requires_grad`, `backward`, `grad`, `detach`, blok `NeuralRuby.no_grad { … }`. | Inferencja polityki podczas kroków symulacji bez budowania grafu. Odłączone cele TD. |
| **0.3.0** | `Optim::SGD`, `Optim::AdamW` z `#step` i `#zero_grad`, `NN.clip_grad_norm(parameters, max_norm:)`, `NeuralRuby::Generator.new(seed:)`, `NeuralRuby.rand`, `NeuralRuby.randn`, `Tensor#multinomial(generator:)`, `Model#copy_parameters_from(other)` i `Model#update_parameters_from(other, tau:)`. | REINFORCE, A2C i PPO w RLearningRuby `0.4.0`, sieć docelowa DQN, szum eksploracji TD3 i aktualizacja Polyaka w SAC. |
| **0.4.0** | `Model#state`, `Model#load_state`, `save_checkpoint` i `load_checkpoint` z argumentem `metadata:`, `Generator#state` i `Generator.restore(state)`, `NN.conv2d`, `model.training=`. | Wznawianie treningu w RLearningRuby `0.6.0`. Metadane RL zapisuje pod prefiksem `rlearningruby.`. Obserwacje z kamery w scenariuszu chwytania z RLearningRuby `0.8.0`. |
| **0.5.0** | `NeuralRuby::ONNX.load` i `ONNX::Model#call`. | Uruchamianie polityk wytrenowanych poza NeuralRuby w symulatorze RoboticRuby. |
| **0.6.0** | Zwalnianie GVL podczas oczekiwania na GPU, ponowne użycie buforów, grupowanie poleceń. | Środowiska wektorowe i kolektory w RLearningRuby `0.6.0` oraz pętla sterowania RoboticRuby działająca równolegle z inferencją. |
| **0.7.0** | `NeuralRuby::ONNX.export` i pakiety diagnostyczne z poleceniami `version`, `compatibility` i `benchmark`. | Eksport polityki do wdrożenia. Pakiet uruchamiany przez program RoboticRuby ze ścieżki `NEURALRUBY_EXECUTABLE`. |
| **1.0.0** | Stabilne API z tej tabeli w Rust i Ruby. | Stabilna macierz zgodności trzech gemów i pakietów diagnostycznych. |

Nazwy metod z tej tabeli trafiają do [inwentarza API Ruby](docs/ruby-api-inventory.md#współpraca-z-roboticruby-i-rlearningruby--interoperability). W Rust te same operacje mają nazwy z `snake_case`, a wyniki typu `Result<_, neuralruby::Error>`.

### Pakiety diagnostyczne dla RoboticRuby

Program diagnostyczny RoboticRuby uruchamia plik AppImage lub EXE NeuralRuby wskazany przez `NEURALRUBY_EXECUTABLE` jako proces potomny. RoboticRuby `0.0.1` potrzebuje go wcześniej niż stabilnych pakietów `0.7.0`, dlatego wydanie testowe pakietu diagnostycznego może je wyprzedzić. Kontrakt CLI jest wersjonowany:

| Polecenie | Wynik na standardowym wyjściu | Kod wyjścia |
| --- | --- | --- |
| `version` | JSON z `name`, `version`, `cli_version`, wersjami Ruby i Rust. | `0` |
| `compatibility` | JSON z urządzeniem Vulkan, trybem, sterownikiem, wynikiem dodawania `[4.0, 6.0]` i statusem `ok`. | `0` przy sukcesie, `1` przy błędzie urządzenia lub wyniku |
| `benchmark` | JSON w schemacie benchmarku `vulkan` z sekcji [Benchmarki](#benchmarki). | `0` przy sukcesie, `1` przy błędzie |

Nieznane polecenie lub argument kończy się kodem `2` i opisem na standardowym wyjściu błędów. Komunikaty diagnostyczne nigdy nie trafiają na standardowe wyjście, żeby RoboticRuby zawsze mógł je sparsować.

### Przykład: polityka uczona na symulatorze

Skrypt uczy politykę metodą REINFORCE utrzymywać zadaną wysokość w idealnym świecie RoboticRuby. Wymaga NeuralRuby `0.3.0`, a z pozostałych gemów używa API już dostępnego w RoboticRuby `0.0.1` i RLearningRuby `0.0.1`. Nazwy NeuralRuby pochodzą z tabeli powyżej.

```ruby
require 'robotic_ruby'
require 'neural_ruby'
require 'rlearning_ruby'

TARGET_M = 12.0
VELOCITIES = [-1.0, 0.0, 1.0].freeze # m/s, komendy trybu idealnego

device = NeuralRuby::Device.vulkan
rng = NeuralRuby::Generator.new(seed: 42)
policy = NeuralRuby::NN::MLP.new([2, 32, VELOCITIES.size], activation: :tanh, device:, generator: rng)
optimizer = NeuralRuby::Optim::AdamW.new(policy.parameters, lr: 1e-3)

200.times do
  world = RoboticRuby::World.new(:ideal, 10.0, 0.1)
  log_probs = []
  rewards = []
  50.times do
    state = world.state
    features = [[state.fetch(:height_m) - TARGET_M, state.fetch(:velocity_m_s)]]
    log_p = NeuralRuby::NN.log_softmax(policy.call(NeuralRuby.tensor(features, device:)), dim: 1)
    action = log_p.exp.multinomial(generator: rng) # kształt [1, 1], typ :i32
    log_probs << log_p.gather(dim: 1, index: action)
    next_state = world.step(VELOCITIES.fetch(action.to_i))
    rewards << -(next_state.fetch(:height_m) - TARGET_M).abs
  end
  returns = RLearningRuby.discounted_tensor_returns(NeuralRuby.tensor(rewards, device:), gamma: 0.99)
  loss = -(NeuralRuby.concat(log_probs).reshape([-1]) * returns).mean
  optimizer.zero_grad
  loss.backward
  optimizer.step
end
```

Zwroty z RLearningRuby nie mają gradientu, więc gradient płynie tylko przez $\log\pi_\theta(a_t\mid s_t)$. Później ten sam skrypt może zamienić `RoboticRuby::World` na model MuJoCo albo profil sprzętowy przez konfigurację RoboticRuby, bez zmian w części NeuralRuby.

### Matematyka operacji dla RL

- **`gather`.** Wzdłuż `dim: 1` wynik ma kształt tensora indeksów $I$ i wartości $y_{b,j}=x_{b,I_{b,j}}$. Indeks spoza $[0,d)$ zwraca błąd kształtu przed wysłaniem polecenia. Gradient sumuje $\partial L/\partial y_{b,j}$ w pozycji $(b,I_{b,j})$.
- **`multinomial`.** Dla wiersza prawdopodobieństw $p$ z $\sum_k p_k>0$ generator Philox daje $U\in[0,1)$, a wynikiem jest najmniejsze $k$, dla którego $\sum_{i\le k}p_i>U\sum_i p_i$. Wartości ujemne, NaN albo zerowa suma zwracają błąd. Operacja nie ma gradientu.
- **Strata Hubera.** Dla $u=\hat y-y$ i $\delta>0$: $\ell_\delta(u)=\tfrac12u^2$ przy $\lvert u\rvert\le\delta$, w przeciwnym razie $\delta(\lvert u\rvert-\tfrac12\delta)$. Pochodna wynosi $\operatorname{clip}(u,-\delta,\delta)$.
- **Przycinanie normy gradientów.** Dla $n=\sqrt{\sum_p\lVert g_p\rVert_2^2}$ każdy gradient mnożymy przez $\min(1,\;m/(n+10^{-6}))$, gdzie $m$ to `max_norm`. Metoda zwraca $n$.
- **Aktualizacja Polyaka.** `update_parameters_from(other, tau:)` liczy $\bar\theta\leftarrow(1-\tau)\bar\theta+\tau\theta$ dla $\tau\in[0,1]$ bez śledzenia gradientów. `copy_parameters_from` to przypadek $\tau=1$. Kształty i urządzenia parametrów muszą się zgadzać.

### Scenariusze BDD

```gherkin
Feature: NeuralRuby inside a RoboticRuby and RLearningRuby script

  Scenario Outline: Load the three gems in any order
    Given a Ruby process with RoboticRuby, NeuralRuby and RLearningRuby installed
    When the script requires them in the order <order>
    Then each gem is identified by its version or pinned commit
    And NeuralRuby adds two tensors on the configured device

    Examples:
      | order                                     |
      | robotic_ruby, neural_ruby, rlearning_ruby |
      | rlearning_ruby, neural_ruby, robotic_ruby |

  Scenario: Compute tensor returns from simulated rewards
    Given an ideal RoboticRuby world at 10 m with a 1 s time step
    And the script commands 1, 2 and 3 m/s and uses the height changes as rewards
    When RLearningRuby computes discounted tensor returns with discount 0.5 on a NeuralRuby device
    Then the returned tensor stays on that device and reads back as [2.75, 3.5, 3.0]

  Scenario: Repeat a seeded policy rollout
    Given a seeded NeuralRuby policy and an ideal RoboticRuby world
    When the script collects the same 50-step rollout twice with the same seed
    Then the actions, rewards and returns are identical

  Scenario: Report a missing device to the RoboticRuby runner
    Given no Vulkan device matches the configured mode
    When RoboticRuby runs the NeuralRuby diagnostic package with "compatibility"
    Then the package exits with status 1 and writes no partial JSON to standard output
```

Pierwsze dwa scenariusze są w [features/interoperability.feature](features/interoperability.feature). Zadanie CI `Interoperability` i lokalne `bundle exec rake interoperability` budują commity RoboticRuby i RLearningRuby przypięte w [.github/interoperability-peers.yml](.github/interoperability-peers.yml). RoboticRuby nie ma jeszcze stałej `VERSION`, więc raport identyfikuje go przypiętym commitem. Trzeci wymaga `0.3.0`, a czwarty pakietu diagnostycznego.

## Benchmarki

Pierwszy pomiar powstanie wraz z działającym dodawaniem `f32` na Vulkanie w `0.0.1`. Zestaw rośnie z każdym etapem i zachowuje wcześniejsze przypadki, aby kolejne wydania dało się porównać na tym samym sprzęcie.

| Od wersji | Przypadek testowy | Raportowane metryki |
| --- | --- | --- |
| **0.0.1** | Dodawanie dwóch wektorów `f32` o długości 1 024, 65 536 i 1 048 576. Ten sam przypadek przez API Rust i skrypt Ruby. | Czas kernela, osobno upload i odczyt, czas całego wywołania, liczba elementów/s. |
| **0.0.3** | `sum` i `matmul` w `f32`. Macierze kwadratowe 256×256 i 1024×1024 oraz przypadek prostokątny 257×513 razy 513×129. | Latencja redukcji i matmul, FLOP/s dla matmul liczone jako $2MNK/t$ według tej samej konwencji w obu implementacjach. |
| **0.2.0** | Forward i backward MLP na ustalonej partii, z grafem budowanym na nowo dla każdej iteracji. | Czas forward i backward oraz szczyt pamięci dla procesu lub urządzenia, z oznaczeniem metody pomiaru. |
| **0.4.0–0.7.0** | Odczyt i zapis pliku Safetensors z parametrami o łącznym rozmiarze 16 MB i 512 MB, import ONNX enkodera, odczyt GGUF z tensorami `F16` i `Q8_0`. Zimna i ciepła pamięć podręczna plików raportowane osobno. | Czas otwarcia pliku i walidacji, czas do załadowania wszystkich tensorów na GPU, przepustowość MB/s, przepustowość dekwantyzacji elementów/s, szczyt pamięci hosta. |
| **0.5.0** | Inferencja enkodera i dekodera przy długości sekwencji 32, 128 i 512. Ustalona konfiguracja modelu, wersja wag i batch size. | Latencja forward i tokeny wejściowe/s. |
| **0.6.0–0.7.0** | Pełny krok treningu dekodera i encoder–decoder oraz krótki trening na stałym zbiorze. Ustalone dane, wagi początkowe i konfiguracja AdamW. | Czasy forward, backward i aktualizacji wag, czas całego kroku, tokeny treningowe/s, szczyt pamięci, czas i liczba kroków do ustalonej wartości straty. |
| **1.0.0** | Pełny zestaw aplikacji i API w `f32` na wspieranych konfiguracjach Linux i Windows, łącznie na dwóch rodzinach GPU. | Raport wydania z wynikami i różnicą względem poprzedniego wydania dla porównywalnych konfiguracji. |

- **Pomiar.** Stałe wejścia i ziarna losowe, rozgrzewka poza pomiarem, osobny pomiar pierwszego uruchomienia, zapis liczby powtórzeń i raport mediany oraz p95. Czas całego wywołania obejmuje oczekiwanie na wynik. Czasy poleceń GPU pochodzą z zapytań timestamp na wspieranej kolejce Vulkan. Przy braku obsługi raport oznacza metrykę GPU jako niedostępną. [Zapytania timestamp Vulkan](https://docs.vulkan.org/spec/latest/chapters/queries.html#queries-timestamps)
- **Porównanie.** Najpierw sprawdzamy poprawność wyników. PyTorch `v2.9.0` służy jako przypięty punkt odniesienia. Dopasowujemy kształty, dtype, precyzję, zakres transferów i synchronizację. Zapisujemy użyty backend PyTorch oraz ustawienia precyzji. Wyniki CPU, programowego Vulkan i fizycznego GPU mają osobne punkty odniesienia. [Sposób pomiaru PyTorch](https://docs.pytorch.org/docs/2.9/benchmark_utils.html)
- **Historia wyników.** Przed publikacją wydania uruchamiamy pełny pomiar dla jego commita przez `bundle exec rake physical_validation` na komputerze z fizycznym GPU. Publiczne PR-y uruchamiają w CI próbę działania benchmarku na programowym Vulkanie. Pomiar fizyczny zapisuje próbki JSON, raport BDD i konfigurację środowiska w `tmp/physical-validation`. Te pliki są dołączane do wydania na GitHub Releases, a raport wydania odsyła do nich.
- **Regresje.** Raport zapisuje commit, model GPU, sterownik, system, wersje Rust i Ruby, parametry modelu oraz konfigurację pomiaru. Porównanie dotyczy tej samej konfiguracji. Progi wydajności ustalimy po zmierzeniu naturalnego rozrzutu na danym runnerze. Podejrzany wynik powtarzamy, a potwierdzoną regresję opisujemy w GitHub Issues wraz z danymi i sposobem odtworzenia.

## Stosowana matematyka

Sekcja definiuje semantykę operacji, którą implementacje Rust, Ruby i shadery Vulkan mają zachować. Wzory przyjmują konwencje PyTorch `v2.9.0`, chyba że opis wskazuje inaczej. Indeksy liczymy od 0, tensory są w układzie row-major, a $\odot$ oznacza iloczyn elementowy. $G=\partial L/\partial Y$ to gradient straty $L$ względem wyniku operacji $Y$. Dla `f32` jednostka zaokrąglenia wynosi $u=2^{-24}$, a $\gamma_n=nu/(1-nu)$.

### 0.0.1 — wektory `f32` i dodawanie na GPU

- **Arytmetyka.** Dodawanie daje $C_i=\mathrm{fl}(A_i+B_i)=(A_i+B_i)(1+\delta_i)$, $\lvert\delta_i\rvert\le u$. Operacja IEEE 754 jest poprawnie zaokrąglana, więc wynik GPU ma być bitowo równy referencji `f32` dla wartości skończonych. NaN propaguje się, $\infty+(-\infty)$ daje NaN, a $(-0)+(-0)=-0$. Sterowniki mogą zerować liczby subnormalne. Testy z subnormalnymi sprawdzają je oddzielnie.
- **Rozmiar.** Wektor długości $N\ge1$ zajmuje $4N$ bajtów. Tworzenie tensora wymaga $4N\le\min(\texttt{maxStorageBufferRange},\texttt{maxMemoryAllocationSize})$. Mnożenie $4N$ jest sprawdzane pod kątem przepełnienia, a pusty wektor zwraca błąd. Oba wejścia muszą mieć tę samą długość i należeć do tego samego urządzenia.
- **Siatka obliczeń.** Szerokość grupy roboczej to $W=\min(256,\texttt{maxComputeWorkGroupSize}_x,\texttt{maxComputeWorkGroupInvocations})$. Liczba grup to $G=\min(\lceil N/W\rceil,\texttt{maxComputeWorkGroupCount}_x)$. Wątek o indeksie globalnym $t$ przetwarza elementy $t,\,t+GW,\,t+2GW,\dots$ mniejsze od $N$. Warunek $i<N$ maskuje ogon ostatniej grupy. Aby $i+GW$ nie przepełniło `uint`, obowiązuje $N\le 2^{32}-1-W\cdot\texttt{maxComputeWorkGroupCount}_x$.
- **Metryki.** Przepustowość to $N/t$ elementów/s. Efektywne pasmo dodawania to $12N/t$ B/s, czyli dwa odczyty i jeden zapis po 4 bajty. Czas GPU to $(T_1-T_0)\cdot\texttt{timestampPeriod}$ ns po zamaskowaniu $\texttt{timestampValidBits}$.

### 0.0.2 — kształty, broadcast i działania elementowe

- **Rozmiar i układ.** Tensor o kształcie $(d_0,\dots,d_{r-1})$ ma $N=\prod_i d_i$ elementów. Skalar ma $r=0$ i $N=1$. Ciągły układ row-major ma kroki $s_i=\prod_{j>i}d_j$, a element o indeksie $(i_0,\dots,i_{r-1})$ leży pod przesunięciem $\sum_k i_k s_k$. Iloczyn $N$ i rozmiar w bajtach są sprawdzane pod kątem przepełnienia.
- **`zeros`, `ones`.** Wypełniają tensor wartościami $0$ lub $1$.
- **`reshape`.** Zachowuje $N$ i kolejność row-major: element o płaskim indeksie $f$ zachowuje pozycję $f$. Jeden wymiar $-1$ przyjmuje wartość $N/\prod_{d_k\ne-1}d_k$, o ile dzielenie jest całkowite. W przeciwnym razie operacja zwraca błąd kształtu.
- **`transpose(a, b)`.** Daje $Y[\dots,i_a,\dots,i_b,\dots]=X[\dots,i_b,\dots,i_a,\dots]$. Widok zamienia kroki $s_a\leftrightarrow s_b$. Kernel, który wymaga ciągłych danych, najpierw materializuje kopię.
- **Broadcast.** Kształty wyrównujemy od końca, a brakujące wymiary uzupełniamy jedynkami. Wymiary $a_k$ i $b_k$ są zgodne, gdy $a_k=b_k$ albo jeden z nich wynosi 1. Wynik ma $d_k=\max(a_k,b_k)$, z wyjątkiem pary zgodnych wymiarów 0 i 1, która daje $d_k=0$. Indeks wejścia to $i_k$, gdy $a_k=d_k$, oraz $0$, gdy $a_k=1$, co odpowiada krokowi $0$ w tym wymiarze.
- **Działania.** $C=A\pm B$, $C=A\odot B$ i $C=A/B$ są liczone elementowo po broadcaście, z jednym zaokrągleniem `f32`. Dzielenie spełnia IEEE 754: $x/0=\pm\infty$ dla $x\ne0$ oraz $0/0=\mathrm{NaN}$.

### 0.0.3 — redukcje i mnożenie macierzy

- **Redukcje po osiach $R$.** $\mathrm{sum}(x)=\sum_{i\in R}x_i$, a suma zbioru pustego wynosi 0. $\mathrm{mean}(x)=\mathrm{sum}(x)/n$, gdzie $n=\prod_{k\in R}d_k$, więc `mean` pustego zbioru daje NaN. $\mathrm{amax}(x)=\max_{i\in R}x_i$ propaguje NaN, a pusta oś zwraca błąd. `keepdim` zostawia zredukowane osie o długości 1.
- **Błąd redukcji.** Sumowanie drzewem o głębokości $\lceil\log_2 n\rceil$ ma ograniczenie $\lvert\hat s-s\rvert\le\gamma_{\lceil\log_2 n\rceil}\sum_i\lvert x_i\rvert$. Suma sekwencyjna ma ograniczenie z $\gamma_{n-1}$. Tolerancje testów redukcji opierają się na tym ograniczeniu, bo kolejność sumowania na GPU może różnić się od referencji.
- **Redukcja w grupie roboczej.** Każda grupa redukuje $W$ elementów w pamięci współdzielonej w $\log_2 W$ krokach, z barierą po każdym kroku. Wątki poza zakresem wnoszą element neutralny: $0$ dla sumy i $-\infty$ dla maksimum. Wyniki częściowe trafiają do kolejnego przebiegu, aż zostanie jedna wartość.
- **`matmul`.** Dla $A\in\mathbb{R}^{M\times K}$ i $B\in\mathbb{R}^{K\times N}$ obowiązuje $(AB)_{ij}=\sum_{k=0}^{K-1}A_{ik}B_{kj}$. Niezgodne $K$ zwraca błąd kształtu. Gdy $K=0$, wynik jest macierzą zer o kształcie $M\times N$. Liczba operacji to $2MNK$, a FLOP/s to $2MNK/t$. Ograniczenie błędu to $\lvert\hat C-C\rvert\le\gamma_K\lvert A\rvert\lvert B\rvert$ elementowo.
- **Kafelkowanie.** Kafelek $T_M\times T_N$ wyniku jest liczony w krokach $T_K$, z kafelkami wejść w pamięci współdzielonej. Kafelki brzegowe zerują elementy spoza macierzy. Intensywność arytmetyczna wynosi $2MNK/(4(MK+KN+MN))$ FLOP/B bez ponownych odczytów, a kafelkowanie ma do niej zbliżyć ruch pamięci.

### 0.1.0 — aktywacje, warstwa liniowa i straty

- **Aktywacje.** $\mathrm{ReLU}(x)=\max(0,x)$, przy czym ReLU zachowuje NaN. Sigmoid to $\sigma(x)=1/(1+e^{-x})$ dla $x\ge0$ oraz $e^{x}/(1+e^{x})$ dla $x<0$, co zapobiega przepełnieniu $e^{-x}$. $\tanh(x)=2\sigma(2x)-1$, a dla $\lvert x\rvert$ bliskich 0 implementacja używa funkcji `tanh` z dokładnością ustaloną w kontrakcie, aby uniknąć utraty cyfr znaczących.
- **Warstwa liniowa.** Dla $X\in\mathbb{R}^{B\times F_{in}}$, $W\in\mathbb{R}^{F_{out}\times F_{in}}$ i $b\in\mathbb{R}^{F_{out}}$ wynik to $Y=XW^\top+b$, z broadcastem $b$ po wierszach. Wiodące wymiary wsadowe są spłaszczane do $B$.
- **Stabilny softmax.** Dla osi o długości $n$ i $m=\max_j x_j$ obowiązuje $\log p_i=(x_i-m)-\log\sum_j e^{x_j-m}$ oraz $p_i=e^{\log p_i}$. Największy wyraz sumy wynosi $1$, więc dla skończonych logitów suma należy do $[1,n]$ i nie powstaje Inf. Gdy $m=+\infty$, wynik jest NaN zgodnie z PyTorch.
- **MSE.** $\ell=\frac1N\sum_i(\hat y_i-y_i)^2$. `reduction: :sum` pomija dzielenie, a `:none` zwraca tensor $(\hat y_i-y_i)^2$.
- **Cross-entropy.** Dla logitów $z\in\mathbb{R}^{B\times C}$ i etykiet $y_n\in\lbrace0,\dots,C-1\rbrace$ strata to $\ell=-\frac1{B'}\sum_{n:y_n\ne\texttt{ignore}}\log\mathrm{softmax}(z_n)_{y_n}$, gdzie $B'$ to liczba nieignorowanych etykiet. Etykieta spoza zakresu zwraca błąd. Wygładzanie etykiet $\varepsilon$ zastępuje cel rozkładem $(1-\varepsilon)\,\mathrm{onehot}(y)+\varepsilon/C$. Testy NaN/Inf są dobierane osobno do kontraktu każdej operacji.

### 0.2.0 — różniczkowanie wsteczne

- **Reguła łańcuchowa.** Graf jest DAG-iem operacji. `backward` przechodzi go w odwrotnym porządku topologicznym i dla każdej operacji liczy iloczyn wektor–jakobian $\bar x=J^\top\bar y$. Gradient wejścia używanego przez kilka ścieżek jest sumą wkładów: $\bar x=\sum_p\bar x^{(p)}$. Wynik nieskalarny wymaga jawnego gradientu początkowego. Dla skalara domyślny gradient początkowy to $1$.
- **Działania elementowe.**

  | Operacja | $\partial L/\partial A$ | $\partial L/\partial B$ |
  | --- | --- | --- |
  | $A+B$ | $G$ | $G$ |
  | $A-B$ | $G$ | $-G$ |
  | $A\odot B$ | $G\odot B$ | $G\odot A$ |
  | $A/B$ | $G/B$ | $-G\odot A/B^2$ |

- **Broadcast.** Gradient wejścia o kształcie $a$, rozciągniętego do $d$, to $\mathrm{sum}(G)$ po osiach dodanych z przodu oraz po osiach, gdzie $a_k=1<d_k$, z `keepdim` dla tych drugich. Wynik ma dokładnie kształt $a$.
- **Kształty i redukcje.** Gradient `reshape` to `reshape` gradientu do kształtu wejścia. Gradient `transpose(a, b)` to `transpose(a, b)` gradientu. Dla `sum` gradient to $G$ rozciągnięte na zredukowane osie, a dla `mean` dodatkowo podzielone przez $n$. Dla `amax` gradient trafia do pozycji maksimum. Przy remisie $k$ pozycji każda otrzymuje $G/k$, jak w PyTorch.
- **`matmul`.** Dla $C=AB$: $\partial L/\partial A=GB^\top$, $\partial L/\partial B=A^\top G$.
- **Aktywacje.** $\mathrm{ReLU}'(x)=[x>0]$, więc pochodna w 0 wynosi 0. $\sigma'(x)=\sigma(x)(1-\sigma(x))$ i $\tanh'(x)=1-\tanh^2(x)$. Obie pochodne korzystają z zapisanego wyniku operacji.
- **Warstwa liniowa.** Dla $Y=XW^\top+b$: $\partial L/\partial X=GW$, $\partial L/\partial W=G^\top X$ oraz $\partial L/\partial b=\sum_n G_n$.
- **Softmax i log-softmax.** Dla wiersza $p=\mathrm{softmax}(x)$ i gradientu $g$ względem $p$ gradient logitów to $p\odot(g-p^\top g)$. Dla $\log p$ i gradientu $g$ względem $\log p$ gradient logitów to $g-p\sum_j g_j$.
- **Straty.** MSE: $\partial\ell/\partial\hat y=2(\hat y-y)/N$. Cross-entropy z redukcją średnią: $\partial\ell/\partial z_n=(\mathrm{softmax}(z_n)-q_n)/B'$, gdzie $q_n$ to rozkład celu, a wiersze ignorowane mają gradient 0.
- **Weryfikacja numeryczna.** Różnica centralna $(f(x+he_i)-f(x-he_i))/(2h)$ ma błąd obcięcia $O(h^2)$. Referencję liczymy w `f64` na hoście z $h=10^{-6}\max(1,\lvert x_i\rvert)$. Punkty w odległości mniejszej niż $h$ od nieróżniczkowalności, jak $x=0$ dla ReLU, są pomijane.
- **Graf.** `detach` zwraca tensor z tymi samymi danymi i bez historii. W trybie bez śledzenia gradientów operacje nie zapisują węzłów. Po `backward` graf jest zwalniany. Ponowne wywołanie na tym samym grafie zwraca błąd, chyba że kontrakt API pozwala zachować graf.

### 0.3.0 — optymalizacja, inicjalizacja i mini-batche

- **SGD.** Z momentem $\mu$, tłumieniem $\tau$ i weight decay $\lambda$: $g_t\leftarrow g_t+\lambda\theta_{t-1}$, $b_1=g_1$, $b_t=\mu b_{t-1}+(1-\tau)g_t$. Krok wynosi $\theta_t=\theta_{t-1}-\eta d_t$, gdzie $d_t=g_t+\mu b_t$ dla wariantu Nesterova i $d_t=b_t$ w pozostałych przypadkach. Bez momentu krok to $\theta_t=\theta_{t-1}-\eta g_t$.
- **AdamW.** $m_t=\beta_1m_{t-1}+(1-\beta_1)g_t$, $v_t=\beta_2v_{t-1}+(1-\beta_2)g_t^2$, $\hat m_t=m_t/(1-\beta_1^t)$ i $\hat v_t=v_t/(1-\beta_2^t)$. Krok to $\theta_t=(1-\eta\lambda)\theta_{t-1}-\eta\hat m_t/(\sqrt{\hat v_t}+\epsilon)$. Krok $t$ zaczyna się od 1, $m_0=v_0=0$, a weight decay jest odsprzęgnięty od gradientu. Domyślne wartości to $\beta_1=0.9$, $\beta_2=0.999$, $\epsilon=10^{-8}$ i $\lambda=10^{-2}$.
- **Przycinanie gradientu.** Przycinanie normą globalną daje $g\leftarrow g\cdot\min\bigl(1,\,c/(\lVert g\rVert_2+10^{-6})\bigr)$, gdzie $\lVert g\rVert_2=\sqrt{\sum_p\lVert g_p\rVert_2^2}$ obejmuje wszystkie parametry.
- **Generator losowy.** Losowania pochodzą z generatora licznikowego Philox4x32-10 o ziarnie $s$ i liczniku $c$. Ta sama para $(s,c)$ daje te same liczby na hoście i GPU, niezależnie od podziału pracy. Liczbę $U\sim\mathcal U[0,1)$ tworzymy jako $(x\gg8)\cdot2^{-24}$. Rozkład normalny tworzymy metodą Boxa–Mullera: $\sqrt{-2\ln(1-U_1)}\cos(2\pi U_2)$.
- **Inicjalizacja.** Warstwa liniowa, jak w PyTorch, losuje $W,b\sim\mathcal U(-k,k)$ z $k=1/\sqrt{F_{in}}$. Inicjalizacja Xaviera używa $\mathcal U(-a,a)$ z $a=\sqrt{6/(F_{in}+F_{out})}$. Inicjalizacja Kaiminga dla ReLU używa $\mathcal N(0,2/F_{in})$. Dla splotu $F_{in}=C_{in}k_hk_w/\mathrm{groups}$.
- **Mini-batche.** Każda epoka losuje permutację indeksów algorytmem Fishera–Yatesa z generatora o ziarnie $(s,\text{epoka})$. Zbiór $N$ przykładów daje $\lceil N/B\rceil$ partii, a z `drop_last` $\lfloor N/B\rfloor$ partii. Strata partii jest średnią po jej przykładach.

### 0.4.0 — sploty, pooling, BatchNorm i dropout

- **`conv2d` (korelacja krzyżowa).** Dla wejścia $X\in\mathbb{R}^{N\times C_{in}\times H\times W}$, wag $K\in\mathbb{R}^{C_{out}\times C_{in}/g\times k_h\times k_w}$ i grup $g$:
  $$Y_{n,o,y,x}=b_o+\sum_{c\in\mathcal C(o)}\sum_{i=0}^{k_h-1}\sum_{j=0}^{k_w-1}K_{o,c,i,j}\,X_{n,c,\;ys_h+id_h-p_h,\;xs_w+jd_w-p_w}$$
  $\mathcal C(o)$ to kanały wejściowe grupy kanału $o$, a odczyty poza obrazem wynoszą 0. Długość wyjścia w jednej osi to $\lfloor(L+2p-d(k-1)-1)/s\rfloor+1$ i musi być dodatnia. Liczba operacji to $2NC_{out}H_{out}W_{out}(C_{in}/g)k_hk_w$.
- **Gradient splotu.** $\partial L/\partial b_o=\sum_{n,y,x}G_{n,o,y,x}$. $\partial L/\partial K$ jest korelacją wejścia $X$ z gradientem $G$. $\partial L/\partial X$ jest splotem transponowanym $G$ z $K$, czyli sumą wkładów $G_{n,o,y,x}K_{o,c,i,j}$ do każdej pozycji wejścia, z której czytano. Przypadek $s>1$ obejmuje pozycje wejścia, których nie odczytało żadne okno, a ich gradient wynosi 0.
- **Pooling.** `max_pool2d` liczy maksimum okna, a padding ma wartość $-\infty$. Gradient trafia do pierwszego indeksu maksimum w kolejności row-major. `avg_pool2d` dzieli sumę okna przez $k_hk_w$, gdy `count_include_pad` jest prawdą, a w przeciwnym razie przez liczbę elementów wewnątrz obrazu. Gradient rozdziela $G$ tym samym dzielnikiem. Z `ceil_mode` długość wyjścia używa $\lceil\cdot\rceil$, a ostatnie okno musi zaczynać się w wejściu albo w lewym paddingu.
- **BatchNorm.** W treningu $\mu=\frac1m\sum x$ i $\sigma^2=\frac1m\sum(x-\mu)^2$ po osiach $(N,H,W)$, gdzie $m=NHW$. Wynik to $y=\gamma\hat x+\beta$ z $\hat x=(x-\mu)/\sqrt{\sigma^2+\epsilon}$. Statystyki bieżące są aktualizowane jako $r_\mu\leftarrow(1-\alpha)r_\mu+\alpha\mu$ i $r_{\sigma^2}\leftarrow(1-\alpha)r_{\sigma^2}+\alpha\,\sigma^2\,m/(m-1)$, z $\alpha=0.1$. Ewaluacja używa $r_\mu$ i $r_{\sigma^2}$. Trening z $m=1$ zwraca błąd.
- **Gradient normalizacji.** Dla osi redukcji o liczności $m$ i $\hat g=\gamma\odot G$: $\partial L/\partial x=\frac1{\sqrt{\sigma^2+\epsilon}}\bigl(\hat g-\mathrm{mean}(\hat g)-\hat x\odot\mathrm{mean}(\hat g\odot\hat x)\bigr)$, $\partial L/\partial\gamma=\sum G\odot\hat x$ i $\partial L/\partial\beta=\sum G$. Ten sam wzór obowiązuje dla LayerNorm po osiach cech.
- **Dropout.** W treningu $y=x\odot\xi/(1-p)$, gdzie $\xi_i\sim\mathrm{Bernoulli}(1-p)$ pochodzi z generatora Philox. Gradient to $G\odot\xi/(1-p)$ z tą samą maską. W ewaluacji $y=x$. Dla $p=1$ wynik i gradient wynoszą 0.
- **Checkpoint.** Zapis obejmuje parametry, $m_t$, $v_t$, $t$, statystyki bieżące, stan generatora $(s,c)$ i pozycję w epoce. Wznowienie ma odtworzyć kolejny krok bitowo na tej samej konfiguracji.

### 0.5.0 — inferencja Transformera

- **Embedding.** $E\in\mathbb{R}^{V\times d}$ i $x_t=E_{\mathrm{id}_t}$. Identyfikator spoza $[0,V)$ zwraca błąd. Opcjonalny `padding_idx` ma stały wiersz i zerowy gradient. Wejście modelu skalujemy przez $\sqrt d$, gdy konfiguracja na to wskazuje.
- **Kodowanie pozycji.** Wariant sinusoidalny to $\mathrm{PE}_{pos,2i}=\sin(pos/10000^{2i/d})$ i $\mathrm{PE}_{pos,2i+1}=\cos(pos/10000^{2i/d})$. Wariant uczony to tablica $P\in\mathbb{R}^{L_{max}\times d}$. Pozycja $\ge L_{max}$ zwraca błąd.
- **LayerNorm.** $y=\gamma\odot(x-\mu)/\sqrt{\sigma^2+\epsilon}+\beta$, gdzie $\mu$ i obciążona $\sigma^2$ są liczone po końcowych osiach cech o łącznej liczności $D$.
- **Uwaga.** $\mathrm{Attention}(Q,K,V)=\mathrm{softmax}(QK^\top/\sqrt{d_k}+M)V$, gdzie $Q\in\mathbb{R}^{L_q\times d_k}$, $K\in\mathbb{R}^{L_k\times d_k}$, $V\in\mathbb{R}^{L_k\times d_v}$. Maska addytywna ma $M_{ij}=0$ dla dozwolonych par i $-\infty$ dla wykluczonych. Maska przyczynowa wyklucza $j>i$, a maska paddingu wyklucza klucze będące paddingiem. Maski logiczne są zamieniane na addytywne i sumowane.
- **Całkowicie zamaskowane wiersze.** Gdy wszystkie $M_{ij}=-\infty$, stabilny softmax dawałby $0/0$. Wiersz otrzymuje wtedy $p=0$ i zerowe wyjście, zgodnie z bezpiecznym softmaxem PyTorch.
- **Wiele głów.** Dla $h$ głów $d_k=d_v=d/h$, a $d$ musi być podzielne przez $h$. Głowa $i$ liczy $\mathrm{head}_i=\mathrm{Attention}(XW^Q_i,ZW^K_i,ZW^V_i)$, gdzie $Z=X$ w self-attention. Wynik to $\mathrm{concat}(\mathrm{head}_1,\dots,\mathrm{head}_h)W^O$. Grupowe mnożenie macierzy liczy $C_b=A_bB_b$ dla każdego $b$ w batchu i każdej głowy.
- **Sieć feed-forward.** $\mathrm{FFN}(x)=\phi(xW_1+b_1)W_2+b_2$, gdzie $\phi$ to ReLU lub GELU. GELU ma postać dokładną $\tfrac x2\bigl(1+\mathrm{erf}(x/\sqrt2)\bigr)$ oraz przybliżenie $\tfrac x2\bigl(1+\tanh(\sqrt{2/\pi}(x+0.044715x^3))\bigr)$, wybierane jawnie w konfiguracji.
- **Blok.** Wariant post-LN, domyślny w PyTorch, liczy $x\leftarrow\mathrm{LN}(x+\mathrm{Drop}(\mathrm{Sub}(x)))$. Wariant pre-LN liczy $x\leftarrow x+\mathrm{Drop}(\mathrm{Sub}(\mathrm{LN}(x)))$. Enkoder ma self-attention i FFN. Dekoder przyczynowy ma przyczynowe self-attention i FFN.
- **Koszt.** Jedna warstwa dla sekwencji $L$ wykonuje około $8Ld^2$ FLOP w projekcjach, $4L^2d$ FLOP w $QK^\top$ i $PV$ oraz $4Ld\,d_{ff}$ FLOP w FFN. Przepustowość raportujemy w tokenach/s jako $BL/t$.

### 0.6.0–0.7.0 — trening Transformera

- **Gradient uwagi.** Dla $O=PV$: $\partial L/\partial V=P^\top G$ i $\partial L/\partial P=GV^\top$. Gradient wiersza softmax opisuje sekcja 0.2.0. Dla $S=QK^\top/\sqrt{d_k}$ i gradientu $H$ względem $S$: $\partial L/\partial Q=HK/\sqrt{d_k}$ oraz $\partial L/\partial K=H^\top Q/\sqrt{d_k}$. Pozycje wykluczone przez maskę i całkowicie zamaskowane wiersze mają zerowy gradient względem logitów.
- **Projekcje i głowy.** Gradienty $W^Q,W^K,W^V,W^O$ wynikają z reguły warstwy liniowej. Gradient wejścia self-attention sumuje wkłady z $Q$, $K$ i $V$. W cross-attention gradient wyjścia enkodera sumuje wkłady z $K$ i $V$ wszystkich warstw dekodera.
- **Pozostałe gradienty.** Embedding sumuje gradienty wszystkich wystąpień tego samego identyfikatora: $\partial L/\partial E_v=\sum_{t:\mathrm{id}_t=v}G_t$. Na GPU realizujemy to przez sortowanie lub deterministyczną redukcję, nie przez atomowe dodawanie `f32`. Połączenie resztkowe przekazuje $G$ do obu gałęzi. Pochodna GELU wynosi $\Phi(x)+x\varphi(x)$ dla postaci dokładnej, a gradient LayerNorm opisuje sekcja 0.4.0.
- **Model językowy.** Dla celu $y_{1..T}$ dekoder dostaje wejście przesunięte w prawo, $(\texttt{BOS},y_1,\dots,y_{T-1})$, i przewiduje $y_t$. Strata to średnia cross-entropy po nieignorowanych tokenach. Perpleksja wynosi $\exp(\ell)$.
- **Opcjonalne `f16`.** Wartości są przechowywane w `f16` z $u=2^{-11}$ i maksimum 65504, a iloczyny są akumulowane w `f32`. Skalowanie straty liczy gradienty dla $SL$ i dzieli je przez $S$. Gdy któryś gradient jest Inf lub NaN, krok jest pomijany, a $S$ maleje dwukrotnie. Po $N_g$ udanych krokach $S$ rośnie dwukrotnie. Kopie główne parametrów i stan AdamW pozostają w `f32`.

### 0.4.0–0.7.0 — formaty plików

- **Kolejność bajtów i typy.** Wszystkie trzy formaty zapisują liczby w little-endian. `f16` i `bf16` przechodzą do `f32` dokładnie. Konwersja `f32`→`f16` zaokrągla do najbliższej wartości z remisem do parzystej. Wartości o $\lvert x\rvert\ge65520$ dają $\pm\infty$, a NaN pozostaje NaN. Konwersja `f32`→`bf16` dla bitów $x$ niebędących NaN to $\bigl(x+\texttt{0x7FFF}+((x\gg16)\mathbin{\&}1)\bigr)\gg16$.
- **Safetensors.** Plik ma postać $[\,n\,][\,\text{nagłówek JSON długości } n\,][\,\text{dane}\,]$, gdzie $n$ jest zapisane jako `u64`. Tensor o typie rozmiaru $b$ bajtów i kształcie $(d_0,\dots,d_{r-1})$ ma `data_offsets` $[o_s,o_e)$ względem początku danych, z warunkiem $o_e-o_s=b\prod_i d_i$. Zakresy tensorów są rozłączne, a razem pokrywają cały obszar danych bez luk. Kształt jest row-major, jak w NeuralRuby. Zapis dopełnia nagłówek spacjami tak, aby $8+n$ było wielokrotnością 8.
- **GGUF — układ.** Plik zaczyna się od `GGUF`, wersji `u32 = 3` oraz liczby tensorów i liczby par metadanych w `u64`. Wymiary tensora są zapisane od najszybciej zmiennego: $(ne_0,\dots,ne_{r-1})$ odpowiada kształtowi NeuralRuby $(ne_{r-1},\dots,ne_0)$, przy $r\le4$. Początek danych to $\lceil p/A\rceil A$, gdzie $p$ jest pozycją po opisach tensorów, a $A$ to `general.alignment` (domyślnie 32, potęga dwójki). Przesunięcie każdego tensora względem początku danych jest wielokrotnością $A$.
- **GGUF — kwantyzacja blokowa.** Bloki mają 32 elementy wzdłuż $ne_0$, więc $ne_0$ musi być podzielne przez 32. Tensor zajmuje $(N/32)\cdot S$ bajtów, gdzie $S$ to rozmiar bloku.

  | Typ | Blok ($S$ bajtów) | Dekwantyzacja |
  | --- | --- | --- |
  | `Q8_0` | skala $d$ w `f16` i 32 wartości `i8` ($S=34$) | $x_i=d\,q_i$ |
  | `Q4_0` | skala $d$ w `f16` i 16 bajtów ($S=18$) | $x_i=d\,(q_i-8)$ |
  | `Q4_1` | skala $d$ i minimum $m$ w `f16` oraz 16 bajtów ($S=20$) | $x_i=d\,q_i+m$ |

  W typach 4-bitowych bajt $j\in[0,16)$ zawiera $q_j$ w czterech młodszych bitach i $q_{j+16}$ w czterech starszych. Zapis `Q8_0` liczy $d=\max_i\lvert x_i\rvert/127$ i $q_i=\mathrm{round}(x_i/d)$, a dla $d=0$ przyjmuje $q_i=0$. Błąd wynosi $\lvert x_i-\hat x_i\rvert\le d/2$ plus błąd zaokrąglenia $d$ do `f16`. Dekwantyzacja na GPU ma dawać bitowo te same wartości `f32` co referencja.
- **ONNX — operatory liniowe.** `Gemm` daje $Y=\alpha\,\mathrm{op}(A)\,\mathrm{op}(B)+\beta C$, gdzie $\mathrm{op}$ transponuje macierz, gdy ustawiono `transA` lub `transB`, a $C$ podlega broadcastowi. `MatMul` rozgłasza wymiary wsadowe jak NumPy. Wektor 1D po lewej stronie jest traktowany jako wiersz, a po prawej jako kolumna, a dodany wymiar jest usuwany z wyniku.
- **ONNX — sploty i pooling.** `pads` ma postać $[p^{b}_1,\dots,p^{b}_n,p^{e}_1,\dots,p^{e}_n]$, więc padding może być asymetryczny, a długość wyjścia to $\lfloor(L+p^b+p^e-d(k-1)-1)/s\rfloor+1$. Dla `auto_pad = SAME_UPPER` wyjście ma $L_{out}=\lceil L/s\rceil$, łączny padding to $P=\max\bigl(0,(L_{out}-1)s+d(k-1)+1-L\bigr)$, a $p^b=\lfloor P/2\rfloor$ i $p^e=P-p^b$. `SAME_LOWER` używa $p^b=\lceil P/2\rceil$. Dlatego kontrakt `conv2d` i poolingu NeuralRuby przyjmuje padding osobno dla każdej strony.
- **ONNX — normalizacja i aktywacje.** `BatchNormalization` w inferencji to $y=\gamma(x-\mu)/\sqrt{\sigma^2+\epsilon}+\beta$ ze statystykami z inicjalizatorów. `LayerNormalization` normalizuje osie od `axis` (domyślnie $-1$) do końca. `Softmax` w opsecie $\ge13$ działa wzdłuż jednej osi `axis`. Wzorzec $0.5x\,(1+\mathrm{erf}(x/\sqrt2))$ jest rozpoznawany jako dokładne GELU.
- **ONNX — maski.** Import zachowuje semantykę grafu. Eksport z PyTorch często maskuje logity skończoną wartością około $-3.4\cdot10^{38}$ zamiast $-\infty$. Całkowicie zamaskowany wiersz daje wtedy rozkład jednostajny, a nie zerowe wyjście natywnej uwagi NeuralRuby. Testy importu porównują wynik z ONNX Runtime, a eksport NeuralRuby zachowuje własną konwencję przez `Where`.
- **Zgodność.** Odczyt i zapis `F32` w Safetensors i GGUF są bitowo odwracalne. `F16` i `BF16` są porównywane bitowo po konwersji według reguł powyżej. Import ONNX jest porównywany z ONNX Runtime według reguł tolerancji poniżej.

### Zgodność numeryczna (0.6.0–1.0.0)

- **Kryterium.** Wynik przechodzi, gdy $\lvert y-y_{ref}\rvert\le\mathrm{atol}+\mathrm{rtol}\lvert y_{ref}\rvert$ dla każdego elementu. Domyślny punkt wyjścia dla małych testów `f32` to `atol=1e-6` i `rtol=1e-5`. NaN i Inf, kształty oraz typy są sprawdzane oddzielnie. NaN musi wystąpić na tych samych pozycjach.
- **Dobór tolerancji.** Działania elementowe z jednym zaokrągleniem są porównywane bitowo. Funkcje przestępne mieszczą się w kilku ULP zgodnie z dokładnością GLSL dla `exp`, `log` i `tanh`. Redukcje i `matmul` po $K$ wyrazach mają $\mathrm{atol}\approx\gamma_K\max_i\sum_k\lvert a_{ik}b_{kj}\rvert$. Złożone modele dziedziczą tolerancję z najdłuższej redukcji w ścieżce i są dokumentowane przy teście.

### Statystyki benchmarków

- **Mediana i p95.** Dla posortowanych próbek $t_{(1)}\le\dots\le t_{(n)}$ mediana to $t_{((n+1)/2)}$ dla nieparzystego $n$ i średnia dwóch środkowych dla parzystego. p95 to wartość o randze $\lceil0.95n\rceil$. Rozgrzewka i pierwsze uruchomienie nie wchodzą do próbek.
- **Rozrzut i regresje.** Rozrzut mierzymy przez $\mathrm{MAD}=\mathrm{median}_i\lvert t_i-\tilde t\rvert$. Próg regresji wyznaczymy z MAD zmierzonego na danym runnerze. Zmiana względna to $\Delta=\tilde t_{new}/\tilde t_{old}-1$, a przyspieszenie względem PyTorch to $\tilde t_{ref}/\tilde t$, oba dla tej samej konfiguracji.
- **Przepustowość.** Elementy/s to $N/\tilde t$, FLOP/s to $F/\tilde t$, gdzie $F$ podano przy każdej operacji, a tokeny/s to $BL/\tilde t$.

## Szkic dokumentacji

| Rozdział | Treść |
| --- | --- |
| Instalacja i szybki start / Installation and quickstart | Sterownik i loader Vulkan, wymagania Rust/MRI, gem i crate, polecenie diagnostyczne, pierwszy tensor GPU, typowe błędy. |
| API Rust / Rust API | Typy, sygnatury i przykłady w rustdoc. Kontrakty pamięci, urządzeń i bezpieczeństwa na granicy `unsafe`. |
| Skrypty Ruby / Ruby scripting | `require "neural_ruby"`, wyjątki, tworzenie modelu, trening, odczyt tensora i wznowienie z checkpointu. |
| Autograd i Transformer / Autograd and Transformer | Śledzenie gradientów, cykl treningu, konfiguracja modeli i masek, przykłady inferencji i treningu w Rust i Ruby, testy zgodności z PyTorch. |
| Formaty modeli / Model formats | Odczyt i zapis Safetensors i GGUF, import i eksport ONNX, obsługiwane typy, kwantyzacje i operatory, konwencje nazw i kształtów, checkpoint NeuralRuby, limity bezpieczeństwa i błędy formatu. |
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

  @v0_4_0
  Scenario: Round-trip parameters through Safetensors
    Given a model with seeded f32 parameters on a Vulkan device
    When the Ruby script saves the parameters to Safetensors and loads the file on the same device
    Then every tensor has the same name, shape, dtype and bits
    And the reference Safetensors reader loads the same tensors

  @v0_5_0
  Scenario: Run an imported ONNX model
    Given an MLP exported from PyTorch to ONNX with opset 17
    When Rust loads the model and runs inference on a Vulkan device
    Then the outputs match ONNX Runtime within the declared tolerance

  @v0_5_0
  Scenario: Reject an ONNX model with an unsupported operator
    Given an ONNX model that contains the operator NonMaxSuppression
    When a Ruby script loads the model
    Then it receives NeuralRuby::FormatError naming NonMaxSuppression

  @v0_6_0
  Scenario: Dequantize a Q8_0 tensor from GGUF
    Given a GGUF file with a Q8_0 tensor written by the reference gguf package
    When the Ruby script loads the tensor as f32
    Then every value equals its block scale times its quantized value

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
| Safetensors | Ruby zapisuje i wczytuje parametry modelu. Nazwy, kształty, typy i bity się zgadzają, a plik czyta biblioteka referencyjna. |
| Import ONNX | Rust wczytuje MLP wyeksportowane z PyTorch. Wyniki na Vulkanie zgadzają się z ONNX Runtime. |
| Nieobsługiwany operator | Ruby wczytuje model ONNX z `NonMaxSuppression`. Otrzymuje `NeuralRuby::FormatError` z nazwą operatora. |
| Kwantyzacja GGUF | Ruby wczytuje tensor `Q8_0`. Każda wartość to skala bloku razy wartość skwantyzowana. |
| Trening dekodera | Ruby uruchamia trening na fizycznej karcie. Strata na stałym zbiorze spada, a logity, gradienty i aktualizacja pierwszego kroku zgadzają się z PyTorch. |
| Cross-attention | Rust trenuje model encoder–decoder z maską źródła. Logity i gradienty zgadzają się z PyTorch, a zamaskowany token nie wpływa na logity docelowe. |

## GitHub Actions i GitHub Issues

- Workflow `CI` sprawdza dokumentację w pull requestach, po pushu na `main` i przy ręcznym uruchomieniu. Nowszy przebieg tego samego typu dla tego samego refu anuluje starszy. Gdy pojawi się główny `Cargo.toml`, CI uruchomi `cargo fmt`, Clippy i testy workspace. Gdy dostępny będzie także `Gemfile`, zbuduje rozszerzenie przez `bundle exec rake compile`, uruchomi RuboCop, `bundle exec rake test` i Cucumber bez scenariuszy `@physical_gpu`. Brak manifestu trafia do podsumowania CI jako pominięcie.
- Każdy pull request przechodzi `reuse lint` (zgodność ze specyfikacją REUSE: licencja i prawa autorskie każdego pliku) oraz kontrolę dostępności plików Markdown: jeden nagłówek pierwszego poziomu, brak przeskoków poziomów, tekst alternatywny obrazów, opisowy tekst odnośników i nagłówki tabel. Nowe pliki dostają nagłówek SPDX albo wpis w `REUSE.toml`.
- Integracja na runnerze GitHub używa Mesa Lavapipe i ustawia `NEURALRUBY_VULKAN_MODE=software`. Wydanie wymaga oddzielnego, lokalnego przebiegu `bundle exec rake physical_validation` na fizycznym GPU. Zadanie ustawia `NEURALRUBY_VULKAN_MODE=physical`, wymaga udanego preflight `vulkaninfo` i uruchamia scenariusze `@physical_gpu`. Warstwa testów i benchmarków korzysta z tej zmiennej do jawnego wyboru polityki urządzeń. Porównania wydajności używają wyłącznie wyników z fizycznych GPU.
- Benchmark w pakiecie Cargo `neuralruby` ma cel `vulkan` z własnym harness, uruchamiany przez `cargo bench --locked -p neuralruby --bench vulkan`. Harness odczytuje `NEURALRUBY_BENCH_MODE` (`smoke` lub `full`) i zapisuje do `NEURALRUBY_BENCH_OUTPUT` obiekt JSON z niepustą tablicą `samples`. Tryb `smoke` używa krótkich przypadków bez progów wydajności. Pełny przebieg zapisuje pomiary i metadane sprzętu. `Cargo.lock` musi być częścią wersjonowanego workspace.
- GitHub Actions nie ma workflow z fizycznym GPU. Testy sprzętowe i pełny benchmark uruchamia opiekun wydania na własnym komputerze z kartą Vulkan, na commicie przeznaczonym do wydania. Komputer potrzebuje sterownika Vulkan, `vulkaninfo`, Rust, Ruby i narzędzi do budowy rozszerzenia opisanych w [BUILDING_LINUX.md](BUILDING_LINUX.md) lub [BUILDING_WINDOWS.md](BUILDING_WINDOWS.md).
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
| **0.4.0** | Convolution, pooling, BatchNorm and checkpoints. Safetensors read and write, also used as the checkpoint container. Restored training reproduces the next step on the same configuration. |
| **0.5.0** | Transformer inference with encoder blocks, causal decoder blocks, positional information and multi-head attention. Tests cover padding, causal and fully masked rows. ONNX import for inference, matching ONNX Runtime. |
| **0.6.0** | Autograd for the causal decoder and language-model training on Vulkan. Test gradients against PyTorch. Reuse buffers and pipelines, batch dispatches and measure GPU time. GGUF read and write with `F32`, `F16`, `BF16`, `Q8_0`, `Q4_0` and `Q4_1` tensors. |
| **0.7.0** | Cross-attention and encoder–decoder training. ONNX export (opset 17). Second GPU family, preview Linux AppImage and Windows EXE, test crate/gem packages and bilingual migration guides. |
| **1.0.0** | Stable Transformer and first-order Autograd APIs in Rust and Ruby. Vulkan `f32` inference and training, versioned checkpoints, stable ONNX, Safetensors and GGUF support, crate/gem releases and stable application downloads. |

Version 1.0 requires encoder inference, causal decoder training and an encoder–decoder training step through both public APIs. The tests compare the forward pass, gradients and optimizer updates against PyTorch, verify checkpoint resumption and cover physical GPUs on Linux and Windows.

NeuralRuby reads and writes models without Python. Safetensors arrives in `0.4.0` and stores NeuralRuby checkpoints. ONNX import for inference (opsets 17–21) arrives in `0.5.0` and ONNX export (opset 17) in `0.7.0`. GGUF version 3 with `F32`, `F16`, `BF16` and the `Q8_0`, `Q4_0` and `Q4_1` block quantizations arrives in `0.6.0`, dequantized to `f32`. All parsers treat model files as untrusted input and validate sizes, offsets and types before allocating GPU memory. Running external GGUF language-model architectures, K-quants and ONNX training graphs remain to be evaluated.

A user script can load the RoboticRuby, NeuralRuby and RLearningRuby gems in one MRI process, in any order, and each gem also loads on its own. NeuralRuby owns tensors, Vulkan devices, layers, autograd, optimizers, random generators and checkpoints. RLearningRuby owns environments, replay, returns and agents. RoboticRuby owns simulation, MuJoCo, DDS and hardware. The gems exchange data only through their public Ruby or Rust APIs. NeuralRuby rejects a `Hash` of robot state, so the script chooses the feature order explicitly, and every host transfer is counted in `Device#stats`. Errors keep the `NeuralRuby::Error` hierarchy, and randomness comes only from an explicit, restorable `NeuralRuby::Generator`. The API grows with the releases: batches and pointwise `exp`, `log` and `clamp` in `0.0.2`, `argmax` and `gather` with `:i32` indices in `0.0.3`, an `MLP` model and Huber loss in `0.1.0`, `no_grad` in `0.2.0`, generators, `multinomial`, gradient-norm clipping and Polyak parameter updates in `0.3.0`, checkpoint metadata and generator state in `0.4.0`, and GPU waits that release the GVL in `0.6.0`. A versioned diagnostic CLI (`version`, `compatibility`, `benchmark`, JSON on standard output) serves RoboticRuby's `NEURALRUBY_EXECUTABLE` runner, with a preview ahead of the `0.7.0` packages. From `0.0.2`, CI builds pinned RoboticRuby and RLearningRuby revisions and runs a shared script on Mesa Lavapipe.

Benchmarks start in `0.0.1` with Vulkan tensor addition and expand to matrix operations, Autograd, Transformer inference and end-to-end training. Release runs will report kernel, transfer and end-to-end times, throughput, memory use and comparison against a pinned PyTorch version. GitHub Actions will retain raw samples and release summaries, with hardware and software configurations recorded for reproducibility.

GitHub Actions will build the Linux x86_64 AppImage and Windows x86_64 EXE from the same version tag. Both packages will bundle Ruby and the native Rust extension and will rely on the system Vulkan driver. Each package must run the same Ruby example on a physical GPU before both artifacts and their SHA-256 checksums are published. [GitHub Releases](https://github.com/InzLukaszFuszara/NeuralRuby/releases)

The mathematics section defines, release by release, the forward formulas, gradients and edge cases for indexing, broadcasting, reductions, matrix multiplication, activations, losses, optimizers, random initialization, convolution, pooling, normalization, dropout and attention, the ONNX, Safetensors and GGUF file layouts and quantizations, together with the numerical tolerance rules and benchmark statistics. The documentation covers installation, Rust and Ruby APIs, operator contracts, contributing and compatibility. Every pull request passes `reuse lint` and an accessibility check of the Markdown documentation (one level-1 heading, no skipped heading levels, image alternative text, descriptive link text and table headers). With the implementation in place, CI checks Rust formatting and runs Clippy, Rust and Ruby unit tests, RuboCop, Cucumber and the software Vulkan benchmark smoke test. Physical GPU BDD and full benchmarks run locally on a machine with a Vulkan GPU through `bundle exec rake physical_validation`. Every implementation issue should name its milestone, Rust/Ruby behavior, device limits and BDD acceptance criteria.
