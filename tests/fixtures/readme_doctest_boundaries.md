````rust
let example = r#"before
```
after"#;
assert_eq!(example.lines().collect::<Vec<_>>(), ["before", "```", "after"]);
````

```rust,no_run
panic!("compile only");
```

```rust,should_panic
panic!("expected doctest panic");
```
