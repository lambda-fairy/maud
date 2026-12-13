#![doc(html_root_url = "https://docs.rs/maud_macros/0.28.0")]
#![allow(clippy::large_enum_variant)]
#![allow(clippy::needless_pass_by_value)]

extern crate proc_macro;

mod ast;
mod escape;
mod generate;

use std::iter;

use ast::DiagnosticParse;
use proc_macro2::{Ident, Span, TokenStream};
use proc_macro2_diagnostics::Diagnostic;
use quote::quote;
use syn::parse::{ParseStream, Parser};

#[proc_macro]
pub fn html(input: proc_macro::TokenStream) -> proc_macro::TokenStream {
    let output_ident = Ident::new("__maud_output", Span::mixed_site());
    let input: TokenStream = input.into();

    // Heuristic: the size of the resulting markup tends to correlate with the
    // code size of the template itself
    let size_hint = input.to_string().len();

    let (markups, extra_tokens) = parse(input);

    let expanded = markups.map(move |markups| {
        let output_ident_clone = output_ident.clone();
        match generate::generate_maybe_string_literal(markups, output_ident_clone) {
            Ok(literal) => quote!(maud::Html::from_already_escaped_const(#literal)),
            Err(stmts) => quote! {
                let mut #output_ident = maud::macro_private::output_new(#size_hint);
                #stmts
                maud::macro_private::output_finish(#output_ident)
            },
        }
    });

    quote! {{
        #extra_tokens
        extern crate maud;
        #expanded
    }}
    .into()
}

#[proc_macro]
pub fn html_lazy(input: proc_macro::TokenStream) -> proc_macro::TokenStream {
    let output_ident = Ident::new("__maud_output", Span::mixed_site());

    let (markups, extra_tokens) = parse(input.into());

    let expanded = markups.map(move |markups| {
        let output_ident_clone = output_ident.clone();
        let stmts = generate::generate(markups, output_ident_clone);
        quote! {
            maud::macro_private::html_lazy_new(move |mut #output_ident: &mut maud::Output| { #stmts })
        }
    });

    quote! {{
        #extra_tokens
        extern crate maud;
        #expanded
    }}
    .into()
}

fn parse(input: TokenStream) -> (Option<ast::Markups<ast::Element>>, TokenStream) {
    let mut diagnostics = Vec::new();
    let result = Parser::parse2(
        |input: ParseStream| ast::Markups::diagnostic_parse(input, &mut diagnostics),
        input,
    );
    let diag_tokens = diagnostics.into_iter().map(Diagnostic::emit_as_expr_tokens);

    match result {
        Ok(markups) => (Some(markups), diag_tokens.collect()),
        Err(err) => (
            None,
            diag_tokens
                .chain(iter::once(err.to_compile_error()))
                .collect(),
        ),
    }
}
