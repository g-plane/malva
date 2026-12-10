Malva is a configurable, smart and fast CSS, SCSS, Sass and Less formatter.

## Basic Usage

You can format source code string by using [`format_text`] function.

```rust
use malva::{config::FormatOptions, format_text, Syntax};

let options = FormatOptions::default();
assert_eq!("a {
  color: red;
}
", &format_text("a{color:red}", Syntax::Css, &options).unwrap());
```

For detailed documentation of configuration,
please refer to [Configuration](https://github.com/g-plane/malva/blob/main/docs/config.md) on GitHub.

If there're syntax errors in source code, it will return `Err`:

```rust
use malva::{config::FormatOptions, format_text, Syntax};

let options = FormatOptions::default();
assert!(format_text("a{", Syntax::Css, &options).is_err());
```
