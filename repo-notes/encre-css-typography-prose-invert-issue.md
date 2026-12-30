# Issue: `prose-invert` does not work with variants such as `dark:prose-invert`

**Project:** `encre-css-typography`  
**Source:** [`crates/encre-css-typography/src/lib.rs`](https://gitlab.com/encre-org/encre-css/-/blob/main/crates/encre-css-typography/src/lib.rs?ref_type=heads)

## Summary

The `prose-invert` declarations appear to be emitted through `extra_css` instead of as declarations for the `prose-invert` utility. As a result, they are not generated as a utility rule that Encre can wrap in a variant such as `dark:`, and the extra CSS is emitted without a `.prose-invert` selector.

## Reproduction

Register the typography plugin, configure class-based dark mode, and generate CSS from:

```html
<article class="prose prose-slate dark:prose-invert">
  <p>Example text</p>
</article>
```

The source currently declares `PROSE_INVERT_CSS` as a string of custom-property declarations, maps `"prose-invert" => &[]` in `ListProperties.props`, and puts the string under `extra_css["prose-invert"]`. With this implementation, the generated CSS does not contain a dark-variant rule applying the inverted properties to the article.

## Expected behavior

The plugin should emit the inverted properties in a rule scoped to the utility and wrapped by the configured dark variant, conceptually:

```css
.dark .dark\:prose-invert {
  --en-prose-body: var(--en-prose-invert-body);
  --en-prose-headings: var(--en-prose-invert-headings);
  /* remaining inverted prose properties */
}
```

Using `prose-invert` without a variant should likewise apply its properties through a `.prose-invert` utility rule, rather than outputting free-standing declarations.

## Suggested fix

Register the inverted custom properties as the `prose-invert` utility's property list in `ListProperties.props`, and remove the `prose-invert` entry from `extra_css`. This lets Encre generate the utility selector and apply variants to it in the same way as other property-list utilities.
