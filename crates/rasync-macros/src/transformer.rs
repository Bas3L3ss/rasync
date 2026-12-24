use proc_macro2::{ Span, TokenStream };
use quote::{ format_ident, quote };
use syn::{
    Block,
    Expr,
    ExprMacro,
    Result,
    parse::{ Parse, ParseStream },
    visit_mut::{ self, VisitMut },
};

pub struct Transformer {
    depth: usize,
    next_id: usize,
    handles: Vec<syn::Ident>,
    pub block_on_found: bool,
}

impl Transformer {
    pub fn new() -> Self {
        Self {
            depth: 0,
            next_id: 0,
            handles: Vec::new(),
            block_on_found: false,
        }
    }

    fn current_handle(&self) -> Result<&syn::Ident> {
        self.handles
            .last()
            .ok_or_else(||
                syn::Error::new(Span::call_site(), "rasync operation used outside block_on!")
            )
    }

    fn new_handle(&mut self) -> syn::Ident {
        let id = self.next_id;
        self.next_id += 1;

        format_ident!("__rasync_handle_{}", id)
    }

    fn transform_block(&mut self, block: &mut Block) {
        for statement in &mut block.stmts {
            self.visit_stmt_mut(statement);
        }
    }

    fn transform_spawn(&mut self, block: Block) -> Result<TokenStream> {
        let parent = self.current_handle()?.clone();
        let child = self.new_handle();

        let mut body = block;

        self.depth += 1;
        self.handles.push(child.clone());

        self.transform_block(&mut body);

        self.handles.pop();
        self.depth -= 1;

        Ok(
            quote! {
            {
                let #child = #parent.clone();

                #parent.spawn(async move #body)
            }
        }
        )
    }

    fn transform_block_on(&mut self, rt: Expr, mut body: Block) -> Result<TokenStream> {
        if self.block_on_found {
            return Err(
                syn::Error::new_spanned(
                    body,
                    "only one block_on! invocation is supported per #[rasync::main] function"
                )
            );
        }

        self.block_on_found = true;

        let runtime = self.new_handle();
        let root = self.new_handle();

        self.depth = 0;
        self.handles.push(root.clone());

        self.transform_block(&mut body);

        self.handles.pop();

        Ok(
            quote! {
        {
            let #runtime = #rt;
            let #root = #runtime.handle();

            #runtime.block_on(async move #body)
        }
    }
        )
    }

    fn transform_macro(&mut self, mac: &mut ExprMacro) -> Result<Option<TokenStream>> {
        let name = mac.mac.path.segments
            .last()
            .map(|segment| segment.ident.to_string())
            .unwrap_or_default();

        match name.as_str() {
            "block_on" => {
                let input: BlockOnInput = syn::parse2(mac.mac.tokens.clone())?;

                Ok(Some(self.transform_block_on(input.runtime, input.body)?))
            }

            "spawn" => {
                let body: Block = syn::parse2(mac.mac.tokens.clone())?;

                Ok(Some(self.transform_spawn(body)?))
            }

            "sleep" => {
                let handle = self.current_handle()?.clone();
                let duration: Expr = syn::parse2(mac.mac.tokens.clone())?;

                Ok(Some(quote! {
                    #handle.sleep(#duration)
                }))
            }

            "yield_now" => {
                let handle = self.current_handle()?.clone();

                if !mac.mac.tokens.is_empty() {
                    return Err(
                        syn::Error::new_spanned(&mac.mac, "yield_now! does not accept arguments")
                    );
                }

                Ok(Some(quote! {
                    #handle.yield_now()
                }))
            }

            _ => Ok(None),
        }
    }
}

impl VisitMut for Transformer {
    fn visit_stmt_mut(&mut self, stmt: &mut syn::Stmt) {
        if let syn::Stmt::Macro(stmt_mac) = stmt {
            let mut mac = ExprMacro {
                attrs: stmt_mac.attrs.clone(),
                mac: stmt_mac.mac.clone(),
            };

            match self.transform_macro(&mut mac) {
                Ok(Some(expanded)) => {
                    let expr: Expr =
                        syn::parse2(expanded).expect("generated expression should be valid");
                    *stmt = syn::Stmt::Expr(expr, stmt_mac.semi_token);
                }
                Ok(None) => {
                    visit_mut::visit_stmt_mut(self, stmt);
                }
                Err(error) => {
                    let error = error.to_string();
                    *stmt = syn::parse_quote! {
                        compile_error!(#error);
                    };
                }
            }

            return;
        }

        visit_mut::visit_stmt_mut(self, stmt);
    }

    fn visit_expr_mut(&mut self, expr: &mut Expr) {
        if let Expr::Macro(mac) = expr {
            match self.transform_macro(mac) {
                Ok(Some(expanded)) => {
                    *expr = syn::parse2(expanded).expect("generated expression should be valid");
                }
                Ok(None) => {
                    visit_mut::visit_expr_mut(self, expr);
                }
                Err(error) => {
                    let error = error.to_string();
                    *expr = syn::parse_quote! {
                        compile_error!(#error);
                    };
                }
            }

            return;
        }

        visit_mut::visit_expr_mut(self, expr);
    }
}

struct BlockOnInput {
    runtime: Expr,
    body: Block,
}

impl Parse for BlockOnInput {
    fn parse(input: ParseStream) -> Result<Self> {
        let runtime = input.parse()?;

        input.parse::<syn::Token![,]>()?;

        let body = input.parse()?;

        if !input.is_empty() {
            return Err(input.error("unexpected tokens after block_on! body"));
        }

        Ok(Self { runtime, body })
    }
}
