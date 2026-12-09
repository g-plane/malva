# `linebreakInPseudoParens`

Control whether line break should be inserted in pseudo class/element parens
or not if current line is too long.

Default value is `false`.

## Example for `false`

```css
:where(#p0:checked ~ #play:checked ~ #c1:checked, #p1:checked
  ~ #play:checked
  ~ #c2:checked, #p2:checked ~ #play:checked ~ #cO:checked) {}
```

## Example for `true`

```css
:where(
  #p0:checked ~ #play:checked ~ #c1:checked,
    #p1:checked ~ #play:checked ~ #c2:checked,
    #p2:checked ~ #play:checked ~ #cO:checked
) {}
```
