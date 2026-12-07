# Inwentarz PyTorch / PyTorch source inventory

Punktem odniesienia jest PyTorch `v2.9.0`, commit `0fabc3ba44823f257e70ce397d989c8de5e362c1`. Z rejestru ATen wyodrębniono **2 658 deklaracji**, które obejmują **1 540 nazw bazowych**. Indeks zachowuje nazwy przeciążeń, warianty funkcji/metod oraz wewnętrzne operatory. Tabela poniżej pokazuje wybrane publiczne punkty wejścia w zakresie roadmapy NeuralRuby. [Rejestr natywnych operatorów ATen](https://github.com/pytorch/pytorch/blob/0fabc3ba44823f257e70ce397d989c8de5e362c1/aten/src/ATen/native/native_functions.yaml)

## Nazwy w stylu Ruby / Ruby-style names

[Pełny indeks ATen w TSV](pytorch-aten-operators.tsv) zawiera propozycje nazw Ruby obok niezmienionych identyfikatorów źródłowych. Uwzględnia wszystkie deklaracje z przypiętego rejestru, w tym operatory wewnętrzne, mutacje i warianty wyjściowe. Zakres planowanego publicznego API NeuralRuby opisuje tabela poniżej.

The [complete ATen TSV](pytorch-aten-operators.tsv) places candidate Ruby names alongside exact upstream identifiers. The index includes every declaration in the pinned registry. The API roadmap below identifies the selected operators planned for NeuralRuby.

| Kolumna / Column | Znaczenie / Meaning |
| --- | --- |
| `ruby_method` | Nazwa metody w `snake_case` / Method name in `snake_case`. |
| `ruby_overload` | Etykieta wariantu w `snake_case`, domyślnie `default` / Overload label in `snake_case`, with `default` for the unnamed variant. |
| `operator` | Dokładny identyfikator ATen z przeciążeniem / Exact ATen declaration identifier. |
| `aten_variants` | Formy wywołania w źródle / Upstream function and method forms. |

| ATen | Nazwa Ruby / Ruby name | Wariant / Overload |
| --- | --- | --- |
| `aten::add.Tensor` | `add` | `tensor` |
| `aten::add_.Tensor` | `add!` | `tensor` |
| `aten::add.out` | `add` | `out` |
| `aten::is_pinned` | `pinned?` | `default` |
| `aten::__and__.Scalar` | `bitwise_and` | `scalar` |

Przeciążenia zachowują wspólną nazwę Ruby, a źródłowe aliasy mogą mieć tę samą parę nazwy i wariantu. Identyfikator `operator` jednoznacznie wskazuje rekord. Przykładowy wariant `out` można wystawić w Ruby jako argument nazwany `out:`. Przyrostek `?` oznacza wynik logiczny. Operator elementowy zwracający tensor, taki jak `isnan`, zachowuje nazwę bez `?`.

Ruby overloads share a method name, and upstream aliases can share both the Ruby name and overload label. Use `operator` as the unique record key. An output variant such as `out` can map to a Ruby `out:` keyword. Boolean results use `?`, while elementwise tests such as `isnan` return tensors and keep their original suffix-free name.

## Zakres NeuralRuby / NeuralRuby scope

Nazwy i planowane odpowiedniki Ruby zebrano w osobnym katalogu. The companion catalog lists proposed Ruby entry points. [Inwentarz API NeuralRuby / Ruby API Inventory](ruby-api-inventory.md)

| Obszar / Area | Przykładowe punkty wejścia PyTorch / Selected PyTorch entry points | Plan NeuralRuby |
| --- | --- | --- |
| Tworzenie / Creation | `torch.tensor`, `torch.as_tensor`, `torch.empty`, `torch.zeros`, `torch.ones`, `torch.full`, `torch.arange` | `tensor` w 0.0.1, `zeros/ones` w 0.0.2. Pozostałe do oceny. [Fabryki Python](https://github.com/pytorch/pytorch/blob/0fabc3ba44823f257e70ce397d989c8de5e362c1/torch/csrc/utils/tensor_new.cpp) · [ATen](pytorch-aten-operators.tsv) |
| Kształt / Shape | `Tensor.reshape`, `Tensor.view`, `Tensor.transpose`, `Tensor.permute`, `Tensor.contiguous`, `Tensor.clone`, `torch.cat`, `torch.stack`, `Tensor.select` | `reshape/transpose` w 0.0.2. Pozostałe do oceny. [ATen](pytorch-aten-operators.tsv) |
| Arytmetyka / Arithmetic | `torch.add`, `torch.sub`, `torch.mul`, `torch.div` | `add` w 0.0.1, reszta z broadcastem w 0.0.2. [ATen](pytorch-aten-operators.tsv) |
| Redukcje i algebra / Reduction and algebra | `torch.sum`, `torch.mean`, `torch.amax`, `torch.mm`, `torch.matmul`, `torch.bmm` | Redukcje i `matmul` 2D w 0.0.3. Macierze grupowe w 0.5.0. [ATen](pytorch-aten-operators.tsv) |
| Aktywacje i straty / Activations and losses | `torch.nn.functional.relu`, `sigmoid`, `tanh`, `softmax`, `log_softmax`, `linear`, `mse_loss`, `cross_entropy` | 0.1.0 z początkowym zakresem udokumentowanym dla każdej operacji. [Moduł functional](https://github.com/pytorch/pytorch/blob/0fabc3ba44823f257e70ce397d989c8de5e362c1/torch/nn/functional.py) |
| Gradienty / Gradients | `torch.autograd.backward`, `torch.autograd.grad`, `Tensor.detach` | `backward`, odczyt `grad` z tensora i `detach` w 0.2.0. Funkcyjne `autograd.grad` do oceny. [Autograd](https://github.com/pytorch/pytorch/blob/0fabc3ba44823f257e70ce397d989c8de5e362c1/torch/autograd/__init__.py) · [ATen](pytorch-aten-operators.tsv) |
| Optymalizacja i dane / Optimization and data | `torch.optim.SGD`, `torch.optim.AdamW`, `torch.utils.data.Dataset`, `DataLoader` | 0.3.0 dla optymalizatorów i prostego iteratora mini-batch. [Optymalizatory](https://github.com/pytorch/pytorch/blob/0fabc3ba44823f257e70ce397d989c8de5e362c1/torch/optim/__init__.py) · [Moduł danych](https://github.com/pytorch/pytorch/blob/0fabc3ba44823f257e70ce397d989c8de5e362c1/torch/utils/data/__init__.py) |
| CNN i normalizacja / CNN and normalization | `torch.nn.functional.conv2d`, `max_pool2d`, `avg_pool2d`, `batch_norm` | 0.4.0. [Moduł functional](https://github.com/pytorch/pytorch/blob/0fabc3ba44823f257e70ce397d989c8de5e362c1/torch/nn/functional.py) |
| Stan modelu / Model state | `torch.nn.Module.train`, `eval`, `state_dict`, `load_state_dict`, `torch.save`, `torch.load` | 0.4.0 dla trybów modelu i własnego formatu checkpoint, utrwalanego w 0.7.0. [Module](https://github.com/pytorch/pytorch/blob/0fabc3ba44823f257e70ce397d989c8de5e362c1/torch/nn/modules/module.py) · [Serializacja](https://github.com/pytorch/pytorch/blob/0fabc3ba44823f257e70ce397d989c8de5e362c1/torch/serialization.py) |
| Attention i embeddingi / Attention and embeddings | `torch.nn.functional.embedding`, `layer_norm`, `scaled_dot_product_attention` | 0.5.0. [Moduł functional](https://github.com/pytorch/pytorch/blob/0fabc3ba44823f257e70ce397d989c8de5e362c1/torch/nn/functional.py) |

## Odtwarzanie indeksu / Regenerating the index

1. Z przypiętego YAML pobierz identyfikator z pola `func` przed pierwszym nawiasem otwierającym. Dodaj prefiks `aten::` w kolumnie `operator`. W kolumnie `aten_variants` użyj źródłowego `variants` bez spacji. Domyślna wartość to `function`.
2. Rozdziel identyfikator przy pierwszej kropce na nazwę bazową i przeciążenie. Rozdziel granice CamelCase i małych liter w obu częściach, zapisz je małymi literami i zachowaj istniejące podkreślenia. Puste przeciążenie oznacz jako `default`.
3. Końcowe podkreślenie mutacji zastąp `!`, jeśli rejestr zawiera odpowiednik bez podkreślenia. Pozostałe oznacz `_in_place`. Pary `__and__`, `__or__`, `__xor__`, `__lshift__` i `__rshift__` przechodzą odpowiednio na `bitwise_and`, `bitwise_or`, `bitwise_xor`, `bitwise_left_shift` i `bitwise_right_shift`. Wersje rozpoczynające się od `__i` dostają `!`.
4. Dla deklaracji ze skalarnym wynikiem `bool` dodaj `?` i usuń początkowe `is_`. Użyj `tensor_equal?` dla `equal`, żeby uniknąć konfliktu z Ruby `Object#equal?`, oraz `all_close?` dla `allclose`.
5. Zapisz UTF-8 z separatorami tabulatorowymi i posortuj według `ruby_method`, `ruby_overload` oraz `operator`.

To reproduce the index, extract the exact declaration identifiers and call forms from the pinned YAML, normalize method and overload spelling, apply the mutation and scalar-Boolean conventions above, then sort by Ruby name, overload label and upstream identifier.
