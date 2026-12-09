# `nthPlusSpacing`

Control whether there should be spaces around the `+` or `-` operator in "An+B" selector syntax.

Default value is `false`.

## Example for `false`

```css
:nth-child(2n+1) {}
:nth-child(2n-1) {}
```

## Example for `true`

```css
:nth-child(2n + 1) {}
:nth-child(2n - 1) {}
```
