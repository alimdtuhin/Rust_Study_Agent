# Week 4 — Borrowing in Rust

Borrowing lets a function access a value through a reference while the caller keeps ownership.

The library-book analogy for borrowing: `&T` lets you read the book, while `&mut T` lets you edit it with exclusive access.

Practice exercise: Write a function that takes `&str` and returns its length. Call it with a borrowed `String`, then print the original string.