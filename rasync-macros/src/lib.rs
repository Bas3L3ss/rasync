use proc_macro::TokenStream;
use proc_macro2::{ Ident, Span };
use quote::quote;
use syn::{ parse_macro_input, parse_quote, visit_mut::{ self, VisitMut }, Expr, ItemFn };

struct SpawnRewriter {
    handle: Ident,
    error: Option<syn::Error>,
}

impl VisitMut for SpawnRewriter {
    fn visit_expr_mut(&mut self, expr: &mut Expr) {
        if let Expr::Macro(expr_macro) = expr {
            let is_spawn = expr_macro.mac.path.segments
                .last()
                .is_some_and(|segment| segment.ident == "spawn");

            if is_spawn {
                // spawn!(some_future) -> __rasync_handle.spawn(some_future)
                match syn::parse2::<Expr>(expr_macro.mac.tokens.clone()) {
                    Ok(future) => {
                        let handle = &self.handle;
                        *expr =
                            parse_quote! {
                            #handle.spawn(#future)
                        };
                    }
                    Err(error) => {
                        self.error = Some(error);
                    }
                }

                return;
            }
        }

        visit_mut::visit_expr_mut(self, expr);
    }
}

#[proc_macro_attribute]
pub fn main(_attr: TokenStream, item: TokenStream) -> TokenStream {
    let mut function = parse_macro_input!(item as ItemFn);

    // Ensure this is an async main function.
    if function.sig.ident != "main" {
        return syn::Error
            ::new_spanned(
                &function.sig.ident,
                "#[rasync::main] can only be used on a function named main"
            )
            .to_compile_error()
            .into();
    }

    if function.sig.asyncness.is_none() {
        return syn::Error
            ::new_spanned(&function.sig, "#[rasync::main] requires an async function")
            .to_compile_error()
            .into();
    }

    // We'll use a generated identifier to avoid ordinary name collisions.
    let handle = Ident::new("__rasync_handle", Span::mixed_site());

    // Rewrite every spawn!(...) inside the function body.
    let mut rewriter = SpawnRewriter {
        handle: handle.clone(),
        error: None,
    };

    rewriter.visit_block_mut(&mut function.block);

    if let Some(error) = rewriter.error {
        return error.to_compile_error().into();
    }

    // Remove `async` from the original function.
    function.sig.asyncness = None;

    let original_body = function.block;

    // Generate the synchronous main function.
    function.block = Box::new(
        parse_quote! {
        {
            let rt = ::rasync::runtime::Runtime::new();
            let #handle = rt.handle();

            let result = rt.block_on(async move #original_body);

            result
        }
    }
    );

    (quote! {
        #function
    }).into()
}
