Feature: Resources own concrete or erased application services

  Background:
    Given a task store where task 7 belongs to tenant "acme"
    And concrete, generic-over-erased, and erased resources registered together

  Scenario: Every storage option answers the same protected request
    When user "ada" of tenant "acme" requests "/tasks/7" from each resource
    Then every resource responds with status 200 naming task 7

  Scenario: Another tenant cannot tell the task exists
    When user "bob" of tenant "globex" requests "/tasks/7" from each resource
    Then every resource responds with status 404
    And the response matches the response for missing task 8

  Scenario: An anonymous request never reaches a service
    When an anonymous caller requests "/tasks/7" from each resource
    Then every invocation is denied for missing identity
    And no injected service has been called

  Scenario: A malformed path is rejected by the adapter
    When user "ada" of tenant "acme" requests "/tasks/07" from each resource
    Then every resource responds with status 400
    And no injected service has been called