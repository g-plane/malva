# `operatorLinebreak`

Control whether line break should come before or after operators.

Possible values:

- `"before"`: Line break will come before operators.
- `"after"`: Line break will come after operators.

Default value is `"after"`.

## Example for `"before"`

```css
a {
  width: calc(
    100%
      - (
      var(--sidebar-width) + var(--padding-horizontal) + var(--border-width)
        + var(--margin-horizontal)
        + var(--scrollbar-width)
    )
  );
}
```

## Example for `"after"`

```css
a {
  width: calc(
    100% -
      (
      var(--sidebar-width) + var(--padding-horizontal) + var(--border-width) +
        var(--margin-horizontal) +
        var(--scrollbar-width)
    )
  );
}
```
