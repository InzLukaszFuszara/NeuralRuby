# Inwentarz API NeuralRuby / NeuralRuby Ruby API Inventory

Ten katalog porządkuje wybrane punkty wejścia PyTorch według proponowanego API Ruby. Status określa planowaną wersję funkcji. Pozycje „Do oceny” są propozycjami bez przypisanej wersji. Nazwy modułów, metod i argumentów mogą doprecyzować się do wydania `1.0.0`.

This catalog maps selected PyTorch entry points to proposed Ruby names. Versions indicate planned availability. “TBD” marks candidates without a target release.

- [Inwentarz źródłowy PyTorch v2.9.0 / PyTorch v2.9.0 source inventory](pytorch-inventory.md)
- [2 658 deklaracji ATen i ich nazwy Ruby / Full ATen-to-Ruby TSV](pytorch-aten-operators.tsv)
- [Roadmapa / Roadmap](../ROADMAP.md)

W tabelach `Tensor` oznacza `NeuralRuby::Tensor`, a `Model` oznacza `NeuralRuby::NN::Model`. Zapis `Tensor#add` oznacza metodę instancji, którą skrypt wywołuje jako `tensor.add(other)`. Zapis `NeuralRuby.tensor` wskazuje metodę modułu.

The tables abbreviate `NeuralRuby::Tensor` to `Tensor` and `NeuralRuby::NN::Model` to `Model`. `Tensor#add` denotes an instance method called as `tensor.add(other)`, while `NeuralRuby.tensor` denotes a module method.

## Tensory i kształty / Tensors and shapes

| Proponowane API Ruby / Proposed Ruby API | PyTorch | Wersja / Release |
| --- | --- | --- |
| `NeuralRuby.tensor` | `torch.tensor` | `0.0.1` |
| `NeuralRuby.as_tensor` | `torch.as_tensor` | Do oceny / TBD |
| `NeuralRuby.empty` | `torch.empty` | Do oceny / TBD |
| `NeuralRuby.zeros` | `torch.zeros` | `0.0.2` |
| `NeuralRuby.ones` | `torch.ones` | `0.0.2` |
| `NeuralRuby.full` | `torch.full` | Do oceny / TBD |
| `NeuralRuby.arange` | `torch.arange` | Do oceny / TBD |
| `Tensor#reshape` | `Tensor.reshape` | `0.0.2` |
| `Tensor#view` | `Tensor.view` | Do oceny / TBD |
| `Tensor#transpose` | `Tensor.transpose` | `0.0.2` |
| `Tensor#permute` | `Tensor.permute` | Do oceny / TBD |
| `Tensor#contiguous` | `Tensor.contiguous` | Do oceny / TBD |
| `Tensor#copy` | `Tensor.clone` | Do oceny / TBD |
| `NeuralRuby.concat` | `torch.cat` | `0.0.2` |
| `NeuralRuby.stack` | `torch.stack` | `0.0.2` |
| `Tensor#select_at` | `Tensor.select` | Do oceny / TBD |

## Arytmetyka i algebra / Arithmetic and algebra

| Proponowane API Ruby / Proposed Ruby API | PyTorch | Wersja / Release |
| --- | --- | --- |
| `Tensor#add`, `Tensor#+` | `torch.add` | `0.0.1` (broadcast od / from `0.0.2`) |
| `Tensor#sub`, `Tensor#-` | `torch.sub` | `0.0.2` |
| `Tensor#mul`, `Tensor#*` | `torch.mul` | `0.0.2`, elementowo / elementwise |
| `Tensor#div`, `Tensor#/` | `torch.div` | `0.0.2` |
| `Tensor#sum` | `torch.sum` | `0.0.3` |
| `Tensor#mean` | `torch.mean` | `0.0.3` |
| `Tensor#amax` | `torch.amax` | `0.0.3` |
| `Tensor#matmul` | `torch.mm`, `torch.matmul` | `0.0.3` dla macierzy 2D / for 2D matrices |
| `Tensor#batch_matmul` | `torch.bmm` | `0.5.0` |

W operacjach z przeciążeniami typ argumentu wybiera wariant metody, np. `tensor.add(other_tensor)` lub `tensor.add(2.0)`, jeśli dany wariant jest obsługiwany. Nazwa `add!` jest zarezerwowana dla mutacji, a `out:` dla jawnego tensora wyniku. Te warianty mają status „Do oceny”.

For overloaded operators, the argument type can select the variant, as in `tensor.add(other_tensor)` or `tensor.add(2.0)` where supported. The proposed mutation method `add!` and output keyword `out:` are both TBD.

## Warstwy, aktywacje i straty / Layers, activations and losses

| Proponowane API Ruby / Proposed Ruby API | PyTorch | Wersja / Release |
| --- | --- | --- |
| `NeuralRuby::NN.relu` | `torch.nn.functional.relu` | `0.1.0` |
| `NeuralRuby::NN.sigmoid` | `torch.nn.functional.sigmoid` | `0.1.0` |
| `NeuralRuby::NN.tanh` | `torch.nn.functional.tanh` | `0.1.0` |
| `NeuralRuby::NN.softmax` | `torch.nn.functional.softmax` | `0.1.0` |
| `NeuralRuby::NN.log_softmax` | `torch.nn.functional.log_softmax` | `0.1.0` |
| `NeuralRuby::NN.linear` | `torch.nn.functional.linear` | `0.1.0` |
| `NeuralRuby::NN.mse_loss` | `torch.nn.functional.mse_loss` | `0.1.0` |
| `NeuralRuby::NN.cross_entropy` | `torch.nn.functional.cross_entropy` | `0.1.0` |
| `NeuralRuby::NN.conv2d` | `torch.nn.functional.conv2d` | `0.4.0` |
| `NeuralRuby::NN.max_pool2d` | `torch.nn.functional.max_pool2d` | `0.4.0` |
| `NeuralRuby::NN.avg_pool2d` | `torch.nn.functional.avg_pool2d` | `0.4.0` |
| `NeuralRuby::NN.batch_norm` | `torch.nn.functional.batch_norm` | `0.4.0` |
| `NeuralRuby::NN.embedding` | `torch.nn.functional.embedding` | `0.5.0` |
| `NeuralRuby::NN.layer_norm` | `torch.nn.functional.layer_norm` | `0.5.0` |
| `NeuralRuby::NN.scaled_dot_product_attention` | `torch.nn.functional.scaled_dot_product_attention` | `0.5.0` forward, `0.6.0` backward |

## Autograd, optymalizacja i dane / Autograd, optimization and data

| Proponowane API Ruby / Proposed Ruby API | PyTorch | Wersja / Release |
| --- | --- | --- |
| `Tensor#backward` | `torch.autograd.backward` | `0.2.0`, od tensora wyniku / from an output tensor |
| `Tensor#grad` | `Tensor.grad` | `0.2.0`, odczyt gradientu / gradient accessor |
| `NeuralRuby::Autograd.grad` | `torch.autograd.grad` | Do oceny / TBD |
| `Tensor#detach` | `Tensor.detach` | `0.2.0` |
| `NeuralRuby::Optim::SGD` | `torch.optim.SGD` | `0.3.0` |
| `NeuralRuby::Optim::AdamW` | `torch.optim.AdamW` | `0.3.0` |
| `NeuralRuby::Data::Dataset` | `torch.utils.data.Dataset` | Do oceny / TBD |
| `NeuralRuby::Data::BatchLoader#each` | `torch.utils.data.DataLoader` | `0.3.0`, prosta iteracja mini-batch / basic mini-batch iteration |

## Tryby i zapis stanu / Model modes and checkpoints

| Proponowane API Ruby / Proposed Ruby API | PyTorch | Wersja / Release |
| --- | --- | --- |
| `model.training = true` | `torch.nn.Module.train` | `0.4.0` |
| `model.training = false` | `torch.nn.Module.eval` | `0.4.0` |
| `Model#state` | `torch.nn.Module.state_dict` | `0.4.0` |
| `Model#load_state` | `torch.nn.Module.load_state_dict` | `0.4.0` |
| `NeuralRuby.save_checkpoint` | `torch.save` | `0.4.0`, checkpoint NeuralRuby / NeuralRuby checkpoint |
| `NeuralRuby.load_checkpoint` | `torch.load` | `0.4.0`, checkpoint NeuralRuby / NeuralRuby checkpoint |

## Współpraca z RoboticRuby i RLearningRuby / Interoperability

Te metody wynikają z potrzeb RLearningRuby i RoboticRuby używanych w tym samym skrypcie Ruby. [Kontrakt współpracy](../ROADMAP.md#współpraca-z-roboticruby-i-rlearningruby)

These methods serve RLearningRuby and RoboticRuby when a single Ruby script uses all three gems.

| Proponowane API Ruby / Proposed Ruby API | PyTorch | Wersja / Release |
| --- | --- | --- |
| `NeuralRuby.stack`, `NeuralRuby.concat` | `torch.stack`, `torch.cat` | `0.0.2` |
| `Tensor#exp`, `Tensor#log`, `Tensor#-@` | `torch.exp`, `torch.log`, `torch.neg` | `0.0.2` |
| `Tensor#clamp(min:, max:)` | `torch.clamp` | `0.0.2` |
| `Tensor#minimum`, `Tensor#maximum` | `torch.minimum`, `torch.maximum` | `0.0.2` |
| `Tensor#to_f`, `Tensor#to_i` | `Tensor.item` | `0.0.2` (`to_i` od / from `0.0.3`) |
| `Tensor#argmax(dim:)` | `torch.argmax` | `0.0.3` |
| `Tensor#gather(dim:, index:)` | `torch.gather` | `0.0.3`, indeksy / indices `:i32` |
| `NeuralRuby::NN.huber_loss(delta:)` | `torch.nn.functional.huber_loss` | `0.1.0` |
| `NeuralRuby::NN::MLP` | `torch.nn.Sequential` z / of `Linear` | `0.1.0` |
| `NeuralRuby.no_grad { … }` | `torch.no_grad` | `0.2.0` |
| `NeuralRuby::Generator.new(seed:)`, `#state`, `.restore(state)` | `torch.Generator` | `0.3.0` (`state` od / from `0.4.0`) |
| `NeuralRuby.rand`, `NeuralRuby.randn` | `torch.rand`, `torch.randn` | `0.3.0` |
| `Tensor#multinomial(generator:)` | `torch.multinomial` | `0.3.0` |
| `NeuralRuby::NN.clip_grad_norm(parameters, max_norm:)` | `torch.nn.utils.clip_grad_norm_` | `0.3.0` |
| `Model#copy_parameters_from`, `Model#update_parameters_from(other, tau:)` | `load_state_dict`, `torch.lerp` | `0.3.0` |

## Formaty plików / File formats

Odpowiedniki z PyTorch i pakietów pomocniczych służą tylko do porównań. NeuralRuby nie wymaga ich w środowisku użytkownika. [Zakres formatów](../ROADMAP.md#formaty-modeli-onnx-safetensors-i-gguf)

The reference column names the Python tools used to generate test fixtures. NeuralRuby does not need them at run time.

| Proponowane API Ruby / Proposed Ruby API | Odpowiednik / Reference | Wersja / Release |
| --- | --- | --- |
| `NeuralRuby::Safetensors.load(path, device:, names: nil)` | `safetensors.torch.load_file` | `0.4.0` |
| `NeuralRuby::Safetensors.save(path, tensors, metadata: {})` | `safetensors.torch.save_file` | `0.4.0` |
| `NeuralRuby::ONNX.load(path, device:)`, `ONNX::Model#call` | `onnxruntime.InferenceSession` | `0.5.0` |
| `NeuralRuby::ONNX.export(model, path, inputs:, opset: 17)` | `torch.onnx.export` | `0.7.0` |
| `NeuralRuby::GGUF.load(path, device:, dtype: :f32)`, `#metadata`, `#tensors` | `gguf.GGUFReader` | `0.6.0` |
| `NeuralRuby::GGUF.save(path, tensors, metadata:, quantization: :f32)` | `gguf.GGUFWriter` | `0.6.0` (`:f32`, `:f16`, `:q8_0`) |
| `NeuralRuby::FormatError` | — | `0.4.0` |

Katalog opisuje odpowiedniki funkcjonalne. Szczegóły typów, kształtów, argumentów nazwanych, propagacji gradientów i formatu danych będą częścią kontraktu każdej operacji. The mappings describe corresponding functionality. Precise inputs, shapes, keywords, gradients, and file formats belong to each operation's API contract.
