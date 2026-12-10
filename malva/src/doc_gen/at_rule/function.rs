use super::super::{DocGen, helpers};
use crate::{ctx::Ctx, state::State};
use raffia::{Spanned, ast::*};
use std::mem;
use tiny_pretty::Doc;

impl<'a, 's: 'a> DocGen<'a, 's> for Apply<'s> {
    fn doc(&self, ctx: &Ctx<'a, 's>, state: &State) -> Doc<'s> {
        match self {
            Apply::Ident(ident) => ident.doc(ctx, state),
            Apply::Function(function) => function.doc(ctx, state),
        }
    }
}

impl<'a, 's: 'a> DocGen<'a, 's> for CssType<'s> {
    fn doc(&self, ctx: &Ctx<'a, 's>, state: &State) -> Doc<'s> {
        match self {
            CssType::SyntaxComponent(component) => component.doc(ctx, state),
            CssType::Type(function) => function.doc(ctx, state),
        }
    }
}

impl<'a, 's: 'a> DocGen<'a, 's> for FunctionParam<'s> {
    fn doc(&self, ctx: &Ctx<'a, 's>, state: &State) -> Doc<'s> {
        let mut docs = Vec::with_capacity(1);
        docs.push(self.name.doc(ctx, state));
        let mut pos = self.name.span.end;

        if let Some(ty) = &self.ty {
            let span = ty.span();
            docs.reserve(2);
            docs.push(Doc::space());
            docs.extend(ctx.end_spaced_comments(
                ctx.get_comments_between(mem::replace(&mut pos, span.end), span.start),
            ));
            docs.push(ty.doc(ctx, state));
        }

        if let Some(default_value) = &self.default_value {
            docs.extend(
                ctx.start_spaced_comments(ctx.get_comments_between(pos, default_value.span.start)),
            );
            docs.push(default_value.doc(ctx, state));
        }

        Doc::list(docs)
    }
}

impl<'a, 's: 'a> DocGen<'a, 's> for FunctionParamDefaultValue<'s> {
    fn doc(&self, ctx: &Ctx<'a, 's>, state: &State) -> Doc<'s> {
        if let Some(value) = &self.value {
            Doc::text(": ")
                .concat(ctx.end_spaced_comments(
                    ctx.get_comments_between(self.colon_span.end, value.span().start),
                ))
                .append(value.doc(ctx, state))
        } else {
            Doc::char(':')
        }
    }
}

impl<'a, 's: 'a> DocGen<'a, 's> for FunctionReturnType<'s> {
    fn doc(&self, ctx: &Ctx<'a, 's>, state: &State) -> Doc<'s> {
        Doc::text("returns ")
            .concat(ctx.end_spaced_comments(
                ctx.get_comments_between(self.span.start, self.ty.span().start),
            ))
            .append(self.ty.doc(ctx, state))
    }
}

impl<'a, 's: 'a> DocGen<'a, 's> for FunctionSignature<'s> {
    fn doc(&self, ctx: &Ctx<'a, 's>, state: &State) -> Doc<'s> {
        let mut docs = Vec::with_capacity(3);
        docs.push(self.name.doc(ctx, state));

        docs.push(
            helpers::format_parenthesized(
                helpers::SeparatedListFormatter::new(',', Doc::line_or_space())
                    .with_trailing()
                    .format(
                        &self.params,
                        &self.param_comma_spans,
                        self.open_paren_span.end,
                        ctx,
                        state,
                    ),
                self.params
                    .last()
                    .map_or(self.open_paren_span.end, |param| param.span.end),
                self.close_paren_span.start,
                ctx,
            )
            .group(),
        );

        if let Some(returns) = &self.returns {
            docs.reserve(2);
            docs.push(Doc::space());
            docs.extend(ctx.end_spaced_comments(
                ctx.get_comments_between(self.close_paren_span.end, returns.span.start),
            ));
            docs.push(returns.doc(ctx, state));
        }

        Doc::list(docs)
    }
}

impl<'a, 's: 'a> DocGen<'a, 's> for Mixin<'s> {
    fn doc(&self, ctx: &Ctx<'a, 's>, state: &State) -> Doc<'s> {
        match self {
            Mixin::FunctionSignature(signature) => signature.doc(ctx, state),
            Mixin::Ident(ident) => ident.doc(ctx, state),
        }
    }
}

impl<'a, 's: 'a> DocGen<'a, 's> for Syntax<'s> {
    fn doc(&self, ctx: &Ctx<'a, 's>, state: &State) -> Doc<'s> {
        match self {
            Syntax::Wildcard(..) => Doc::char('*'),
            Syntax::Components(components) => components.doc(ctx, state),
            Syntax::String(str) => str.doc(ctx, state),
        }
    }
}

impl<'a, 's: 'a> DocGen<'a, 's> for SyntaxComponent<'s> {
    fn doc(&self, ctx: &Ctx<'a, 's>, state: &State) -> Doc<'s> {
        match self {
            SyntaxComponent::Single(component) => component.doc(ctx, state),
            SyntaxComponent::TransformList(..) => Doc::text("<transform-list>"),
        }
    }
}

impl<'a, 's: 'a> DocGen<'a, 's> for SyntaxComponents<'s> {
    fn doc(&self, ctx: &Ctx<'a, 's>, state: &State) -> Doc<'s> {
        let mut pos = None;
        let mut docs = Vec::with_capacity(1);
        let mut combinator_spans = self.combinator_spans.iter();
        self.components.iter().for_each(|component| {
            let component_span = component.span();
            if let Some(pos) = pos {
                docs.push(Doc::space());
                docs.extend(
                    ctx.end_spaced_comments(ctx.get_comments_between(pos, component_span.start)),
                );
            }
            docs.push(component.doc(ctx, state));
            if let Some(combinator_span) = combinator_spans.next() {
                docs.reserve(3);
                docs.push(Doc::space());
                docs.extend(ctx.end_spaced_comments(
                    ctx.get_comments_between(component_span.end, combinator_span.start),
                ));
                docs.push(Doc::char('|'));
                pos = Some(combinator_span.end);
            }
        });
        Doc::list(docs)
    }
}

impl<'a, 's: 'a> DocGen<'a, 's> for SyntaxMultiComponent<'s> {
    fn doc(&self, ctx: &Ctx<'a, 's>, state: &State) -> Doc<'s> {
        let mut docs = Vec::with_capacity(1);
        docs.push(self.component.doc(ctx, state));
        if let Some(multiplier) = &self.multiplier {
            docs.push(multiplier.doc(ctx, state));
        }
        Doc::list(docs)
    }
}

impl<'a, 's: 'a> DocGen<'a, 's> for SyntaxMultiplierKind {
    fn doc(&self, _: &Ctx<'a, 's>, _: &State) -> Doc<'s> {
        match self {
            SyntaxMultiplierKind::CommaSeperated => Doc::char('#'),
            SyntaxMultiplierKind::SpaceSeperated => Doc::char('+'),
        }
    }
}

impl<'a, 's: 'a> DocGen<'a, 's> for SyntaxSingleComponent<'s> {
    fn doc(&self, ctx: &Ctx<'a, 's>, state: &State) -> Doc<'s> {
        match self {
            SyntaxSingleComponent::Type(ty) => ty.doc(ctx, state),
            SyntaxSingleComponent::Ident(ident) => ident.doc(ctx, state),
        }
    }
}

impl<'a, 's: 'a> DocGen<'a, 's> for SyntaxType<'s> {
    fn doc(&self, ctx: &Ctx<'a, 's>, state: &State) -> Doc<'s> {
        Doc::char('<')
            .append(self.name.doc(ctx, state))
            .append(Doc::char('>'))
    }
}
