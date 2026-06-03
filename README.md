# Doubly Linked List in Rust

A [doubly linked list](https://en.wikipedia.org/wiki/Doubly_linked_list) implemented in Rust.

In many languages a doubly linked list is a fairly trivial data structure to write.
In Rust it is noticeably more involved, because the language's core guarantees get in
the way of the multiple, mutable, cyclic references that this structure relies on:

- **Ownership** — every value has a single owner, but a doubly linked list needs a node
  to be reachable from more than one place (its predecessor's `next` and its successor's `prev`).
- **Aliasing XOR mutability** — Rust allows *either* many shared references *or* one mutable
  reference, never both. A doubly linked list inherently wants several aliases that can also mutate.
- **Borrowing rules** — the borrow checker rejects the self-referential, cyclic links a node-based
  list is made of.

To satisfy these rules the implementation uses:

- `Rc<RefCell<Node>>` — shared ownership (`Rc`) plus interior mutability (`RefCell`), so nodes can
  have multiple owners and still be mutated.
- `Weak` for the `prev` links — back-references are non-owning, which breaks the reference cycle that
  would otherwise leak memory.

The structure follows the definition described on
[Wikipedia](https://en.wikipedia.org/wiki/Doubly_linked_list): each node holds a value together with
a link to the previous and the next node, and the list keeps a reference to both the first (`head`)
and last (`tail`) nodes.

## Operations

- `push_front` / `push_back` — insert at either end
- `find` — look up a node by value
- `delete` — remove a node and relink its neighbors

## Context

This implementation is part of the challenges from reading
[*Crafting Interpreters*](https://craftinginterpreters.com/).
