Feature: Load the native NeuralRuby extension
  Scenario: A Ruby script can load the native API without opening a device
    When I require NeuralRuby from Ruby
    Then the native device and tensor interfaces are available
