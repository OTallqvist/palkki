mod ir;
mod output;

use proc_macro::TokenStream;

use crate::output::mk_output;

extern crate proc_macro;

#[proc_macro]
pub fn text_widget(input: TokenStream) -> TokenStream {
    let ir: ir::Ir = syn::parse_macro_input!(input);
    mk_output(ir).into()
}
