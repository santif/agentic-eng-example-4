Feature: Fresh produce for pickup
  Scenario: A customer accepts a sealed pack
    Given an avocado at $2.00 and grapes at $4.50 per kilogram
    When the customer orders one avocado and 750 grams of grapes
    Then the estimate is $5.38
    When two pickers try to claim the same preparation
    Then exactly one picker can edit it
    When that picker proposes 810 grams
    Then only the owner can approve the $0.27 difference
    When the owner agrees and the picker packs both items
    Then the final amount is $5.65 and the order is ready for pickup

  Scenario: An interrupted decision
    Given a customer is considering a heavier pack
    When the picker withdraws it and submits a replacement
    Then the first decision cannot authorize the replacement
    When the deadline passes while the scheduler is offline
    Then a late approval still omits the line

  Scenario: A customer chooses flexibility for this order only
    Given the customer selects 750 grams of grapes at $4.50 per kilogram
    Then the maximum with flexibility is $3.54
    When the customer explicitly opts in and a picker records 787 grams
    Then that pack needs no further approval
    But an order with a 788 gram pack requires an exact decision
    And a later order asks first unless the customer chooses again

  Scenario: Reassignment after a shortage
    Given an order for three avocados and a weighed product
    When the first picker supplies two avocados and releases work
    Then the next picker sees both packed avocados
    And earlier assignment credentials cannot change the preparation
    When the remaining product is unavailable and the picker finishes
    Then the two supplied avocados cost $4.00
