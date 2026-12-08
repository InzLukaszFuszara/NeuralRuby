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

The mathematics section defines, release by release, the forward formulas, gradients and edge cases for indexing, broadcasting, reductions, matrix multiplication, activations, losses, optimizers, random initialization, convolution, pooling, normalization, dropout and attention, together with the numerical tolerance rules and benchmark statistics. The documentation covers installation, Rust and Ruby APIs, operator contracts, contributing and compatibility. With the implementation in place, CI checks Rust formatting and runs Clippy, Rust and Ruby unit tests, RuboCop, Cucumber and the software Vulkan benchmark smoke test. Physical GPU BDD and full benchmarks run in the separate workflow from `main`. Every implementation issue should name its milestone, Rust/Ruby behavior, device limits and BDD acceptance criteria.
