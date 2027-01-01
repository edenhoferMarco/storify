# Backlog
> This file resembles the "backlog" of the project with a collection of topics open to do, where to continue and a parking for ideas

## What to do / do next
- [ ] Implement Repositories
  - [x] Traits (ports)
  - [ ] **IN PROGRESS** Impl (Adapters in infrastructure)
    - [ ] **IN PROGRESS** User
    - [ ] **IN PROGRESS** Setup
      - [ ] Connection Pooling via r2d2
      - [x] Table setup via rusqlite_migrate
- [ ] Implement Application Ports (use cases? handlers? - research!)
- [ ] Implement DomainEvents
- [ ] Implement message bus / messaging system
  - [ ] Traits
  - [ ] Impl
- [ ] Research alternative messaging system e.g. nats.io
  - [ ] exchange implementation with alternative
- [ ] add logging framework

## Done
- [x] DDD create
  - [x] Scenarios
  - [x] Context
  - [x] Aggregates
  - [x] Commands & Events
- [x] Implement domain entities and value objects
  - [x] Value Objects 
  - [x] Entities
- [x] Add build pipeline on GH Actions
- [x] Implement Commands

## Parking space
- [ ] Are Directory and File belonging to the same Aggregate Root Space? Or are they own Aggregates? Research in DDD book!
- [ ] Associated types instead of generics for Repository Owner?
- [ ] String in SqliteConfig → Path?