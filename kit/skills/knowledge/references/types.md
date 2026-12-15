# Choosing where a fact belongs

Use the reader's question to select the type. Adapt the type names, directory names and examples to the host. When a host combines types, preserve the distinctions within the document. For each directory, put its question and a short scope note above the member list. The shared instructions should direct people and agents to that page.

| Type and reader | Question | Include and distinguish |
| --- | --- | --- |
| Context · business owner | Who is responsible for what? | Purpose, local vocabulary, authority, what each side supplies and where responsibility ends. Use everyday language. Leave exact thresholds to rules, message names to events and infrastructure to decisions. |
| Domain concept · person doing the work | What does this term mean here? | One definition in its owner's vocabulary, identity or distinguishing properties and a revealing example. Explain a shared technical term for its actual readers. Keep the full lifecycle in states. |
| Requirement · stakeholder | What must someone be able to achieve? | Actor, need, observable result and acceptance examples. Distinguish a promised outcome from a measurement or implementation plan. |
| Rule · domain expert | What determines the outcome? | Conditions, precedence, units, exceptions, outcomes and examples. Investigate equality and the nearest possible inputs on both sides. Flag any unsupported cases in the handoff. |
| Use case · operator or user | How do I complete one task? | Goal, starting conditions, inputs, successful steps, alternatives and what survives a refusal. Focus on the actor. |
| Command · caller | Who can request this change and with what information? | Intent, authority, target and required inputs. Explain identity, retries or concurrency conditions where they apply. Name the source when a message triggers the request. If one public action can mean several intents, state how the caller selects each and what they share on retry. Keep the decision procedure in the workflow. |
| Workflow · domain expert and implementer | How does the owner carry out this process from trigger to result? | Starting request, facts and state, ordered actions and decisions, branches, refusal order, state changes and resulting facts. Explain where work ends, waits or continues elsewhere. Follow the host's actual process boundary. A rule can govern one step. |
| Query · reader and implementer | Who can see what? | Scope, filtering, ordering, omissions, freshness and consistency. Keep mutations in commands. |
| Domain event · owner of a fact | What happened here? | A completed fact, when it becomes true, its identity and what it means locally. Link to any published form. |
| Integration event · producer and consumer | What can another area rely on receiving? | Producer, version, meaning of fields, identity, compatibility and specific delivery or duplicate behavior. Link to one shared definition of common delivery guarantees. Keep wire shapes in contracts and consumer effects in reactions. |
| Aggregate · domain modeler | What must remain consistent together? | Identity, controlled facts and invariants under competing changes. Keep physical layouts in storage contracts. |
| State machine · domain modeler | What can happen next? | Starting and final states, triggers, conditions, valid transitions and effects of invalid or late attempts. |
| Value object · domain modeler | Which values are valid and equal? | Meaning, construction, precision, units, range, equality and representative counterexamples. |
| Reaction · receiving area | What happens in response? | Trigger, recipient, resulting operation or effect, timing, repeated and out-of-order cases. A clock or an external signal may trigger work. Explain the trigger here and link to the workflow for the steps it initiates. |
| Interaction design · user and designer | Can a person understand and complete the task? | Visible options, feedback, recovery, accessibility and a scenario to try. Reserve actual observations for evidence. |
| Quality attribute · operator and evaluator | How well must the system perform? | Target, units, population, conditions and repeatable measurement method. Identify the evidence required to judge the target. Keep dated measurements with their evidence. |
| Decision · maintainer | Why was this approach chosen? | Context, actual choice, alternatives considered, consequences and when to revisit. Do not invent motives from code. |
| Computation · verifier | How can someone reproduce this result? | Exact input, rule, calculation, expected output, execution and independent verification resources. Explain the limits of the evidence. |
| Governance · contributor | Who can authorize or verify this? | Scope, responsibility, evidence, review and invalidation. Separate editorial decisions from technical evidence. |

## One example across types

For a library loan, the context describes who may grant a renewal. The concept defines a renewal as an extension of the existing loan. A rule explains when a reservation prevents renewal. A use case shows the borrower requesting more time. A workflow follows that request through checking the loan and reservation, refusing it or assigning a new due date and recording the result. The event states that the loan was renewed. A reaction explains how a reminder changes. Each entry can retain its own vocabulary even when the technology changes.
