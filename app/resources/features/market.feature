Feature: Protected workspaces
  Scenario: A price changes at checkout
    Given a customer has selected grapes
    When a merchandiser changes the price
    Then the customer sees the current price and retains the requested grams
    And placement is refused until the terms agree

  Scenario: Session isolation
    Given two independent browser logins for one user
    When the identity provider revokes one session
    Then the corresponding connection closes within one second
    And the other login can still use its own channel

  Scenario: An edit conflicts with another device
    Given an unsaved offer price
    When a second tab publishes a different price
    Then the current draft and focus are retained
    And the operator can load the competing change
