#![doc(html_root_url = "https://docs.rs/maud_macros/0.27.0")]
#![allow(clippy::large_enum_variant)]
#![allow(clippy::needless_pass_by_value)]

extern crate proc_macro;

mod ast;
mod escape;
mod generate;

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

    let expanded = expand(input, output_ident.clone());

    quote! {{
        extern crate maud;
        let mut #output_ident = maud::macro_private::context_new(#size_hint);
        #expanded
        maud::macro_private::context_finish(#output_ident)
    }}
    .into()
}

#[proc_macro]
pub fn html_lazy(input: proc_macro::TokenStream) -> proc_macro::TokenStream {
    let output_ident = Ident::new("__maud_output", Span::mixed_site());
    let expanded = expand(input.into(), output_ident.clone());
    quote! {{
        extern crate maud;
        maud::macro_private::html_lazy_new(move |mut #output_ident: &mut maud::Context| #expanded)
    }}
    .into()
}

fn expand(input: TokenStream, output_ident: Ident) -> TokenStream {
    let mut diagnostics = Vec::new();
    let markups = match Parser::parse2(
        |input: ParseStream| ast::Markups::diagnostic_parse(input, &mut diagnostics),
        input,
    ) {
        Ok(data) => data,
        Err(err) => {
            let err = err.to_compile_error();
            let diag_tokens = diagnostics.into_iter().map(Diagnostic::emit_as_expr_tokens);

            return quote! {{
                #err
                #(#diag_tokens)*
            }};
        }
    };

    let diag_tokens = diagnostics.into_iter().map(Diagnostic::emit_as_expr_tokens);

    let stmts = generate::generate(markups, output_ident.clone());
    quote! {{
        extern crate alloc;
        extern crate maud;
        #stmts
        #(#diag_tokens)*
    }}
}
