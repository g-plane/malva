# `hexColorLength`

Control the hex color values in short-hand form or long-hand form.

Possible values:

- `null`: Hex color values will be kept as-is.
- `"short"`: Hex color values will be converted to short-hand form.
- `"long"`: Hex color values will be converted to long-hand form.

Default value is `null`.

## Example for `null`

```css
a {
  color: #fff;
  color: #ffffff;
}
```

## Example for `"short"`

```css
a {
  color: #fff;
}
```

## Example for `"long"`

```css
a {
  color: #ffffff;
}
```
