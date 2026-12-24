use proc_macro::TokenStream;
use quote::quote;
use syn::{ ItemFn, visit_mut::VisitMut };

mod transformer;

use transformer::Transformer;

#[proc_macro_attribute]
pub fn rasync(_attr: TokenStream, item: TokenStream) -> TokenStream {
    let mut function = match syn::parse::<ItemFn>(item) {
        Ok(function) => function,
        Err(error) => {
            return error.into_compile_error().into();
        }
    };

    let mut transformer = Transformer::new();

    transformer.visit_item_fn_mut(&mut function);

    if !transformer.block_on_found {
        return syn::Error
            ::new_spanned(&function.sig, "#[rasync::main] requires a block_on! invocation")
            .into_compile_error()
            .into();
    }

    quote!(#function).into()
}

// Marker macros.
// These should be consumed by #[rasync::main].

#[proc_macro]
pub fn block_on(_input: TokenStream) -> TokenStream {
    (
        quote! {
        compile_error!(
            "block_on! must be used inside a #[rasync::main] function"
        );
    }
    ).into()
}

#[proc_macro]
pub fn spawn(_input: TokenStream) -> TokenStream {
    (
        quote! {
        compile_error!(
            "spawn! must be used inside a #[rasync::main] function"
        );
    }
    ).into()
}

#[proc_macro]
pub fn sleep(_input: TokenStream) -> TokenStream {
    (
        quote! {
        compile_error!(
            "sleep! must be used inside a #[rasync::main] function"
        );
    }
    ).into()
}

#[proc_macro]
pub fn yield_now(_input: TokenStream) -> TokenStream {
    (
        quote! {
        compile_error!(
            "yield_now! must be used inside a #[rasync::main] function"
        );
    }
    ).into()
}
