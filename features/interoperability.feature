@interoperability
Feature: NeuralRuby inside a RoboticRuby and RLearningRuby script
  A Ruby script loads RoboticRuby, NeuralRuby and RLearningRuby, built from the
  commits pinned for CI, into one process and uses their public APIs together.
  Run these scenarios with `bundle exec rake interoperability`.

  @v0_0_2
  Scenario Outline: Load the three gems in any order
    Given a Ruby process with RoboticRuby, NeuralRuby and RLearningRuby available
    When the script requires them in the order <order>
    Then each gem is identified by its version or pinned commit
    And NeuralRuby adds two tensors on the configured device

    Examples:
      | order                                     |
      | robotic_ruby, neural_ruby, rlearning_ruby |
      | rlearning_ruby, neural_ruby, robotic_ruby |

  @v0_0_2
  Scenario: Compute tensor returns from simulated rewards
    Given an ideal RoboticRuby world at 10 m with a 1 s time step
    And the script commands 1, 2 and 3 m/s and uses the height changes as rewards
    When RLearningRuby computes discounted tensor returns with discount 0.5 on a NeuralRuby device
    Then the returned tensor stays on that device and reads back as [2.75, 3.5, 3.0]
