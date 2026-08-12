use proc_macro::TokenStream;
use quote::quote;
use syn::{parse_macro_input, ItemFn};

fn route_impl(method: &str, attr: TokenStream, item: TokenStream) -> TokenStream {
    let path = parse_macro_input!(attr as syn::LitStr);
    let input_fn = parse_macro_input!(item as ItemFn);
    
    let fn_name = &input_fn.sig.ident;
    let fn_vis = &input_fn.vis;
    let fn_inputs = &input_fn.sig.inputs;
    let fn_output = &input_fn.sig.output;
    let fn_block = &input_fn.block;
    let fn_attrs = &input_fn.attrs;

    let meta_name = quote::format_ident!("{}_META", fn_name.to_string().to_uppercase());

    let expanded = quote! {
        #(#fn_attrs)*
        #fn_vis const #meta_name: (&'static str, &'static str) = (#method, #path);

        #(#fn_attrs)*
        #fn_vis async fn #fn_name(#fn_inputs) #fn_output {
            #fn_block
        }
    };

    TokenStream::from(expanded)
}

#[proc_macro_attribute]
pub fn get(attr: TokenStream, item: TokenStream) -> TokenStream {
    route_impl("GET", attr, item)
}

#[proc_macro_attribute]
pub fn post(attr: TokenStream, item: TokenStream) -> TokenStream {
    route_impl("POST", attr, item)
}

#[proc_macro_attribute]
pub fn put(attr: TokenStream, item: TokenStream) -> TokenStream {
    route_impl("PUT", attr, item)
}

#[proc_macro_attribute]
pub fn delete(attr: TokenStream, item: TokenStream) -> TokenStream {
    route_impl("DELETE", attr, item)
}

#[proc_macro_attribute]
pub fn patch(attr: TokenStream, item: TokenStream) -> TokenStream {
    route_impl("PATCH", attr, item)
}

/// Attribute macro `#[openapi(...)]` to attach OpenAPI metadata to handler functions.
///
/// Example:
/// ```ignore
/// #[get("/users/{id}")]
/// #[openapi(summary = "Get user by ID", tag = "users")]
/// async fn get_user(...) { ... }
/// ```
#[proc_macro_attribute]
pub fn openapi(_attr: TokenStream, item: TokenStream) -> TokenStream {
    item
}

/// Derive macro for `IntoResponse` on custom error enums or structs.
///
/// Supports attribute `#[status(CODE)]` on enum variants to specify HTTP status codes.
#[proc_macro_derive(IntoResponse, attributes(status))]
pub fn derive_into_response(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as syn::DeriveInput);
    let name = &input.ident;

    let expanded = match &input.data {
        syn::Data::Enum(data_enum) => {
            let arms = data_enum.variants.iter().map(|variant| {
                let var_ident = &variant.ident;
                let mut status_code: u16 = 500;

                for attr in &variant.attrs {
                    if attr.path().is_ident("status") {
                        if let Ok(lit) = attr.parse_args::<syn::LitInt>() {
                            if let Ok(val) = lit.base10_parse::<u16>() {
                                status_code = val;
                            }
                        }
                    }
                }

                match &variant.fields {
                    syn::Fields::Unit => {
                        quote! {
                            Self::#var_ident => {
                                ::rivex_extract::response::into_response::IntoResponse::into_response((
                                    ::rivex_http::StatusCode::from_u16(#status_code).unwrap_or(::rivex_http::StatusCode::INTERNAL_SERVER_ERROR),
                                    stringify!(#var_ident)
                                ))
                            }
                        }
                    }
                    syn::Fields::Unnamed(fields) => {
                        let bindings: Vec<_> = (0..fields.unnamed.len()).map(|i| {
                            quote::format_ident!("f{}", i)
                        }).collect();
                        let binding_list = quote! { ( #(#bindings),* ) };
                        let bindings_fmt = bindings.clone();
                        quote! {
                            Self::#var_ident #binding_list => {
                                ::rivex_extract::response::into_response::IntoResponse::into_response((
                                    ::rivex_http::StatusCode::from_u16(#status_code).unwrap_or(::rivex_http::StatusCode::INTERNAL_SERVER_ERROR),
                                    format!("{}: {:?}", stringify!(#var_ident), (#(#bindings_fmt),*))
                                ))
                            }
                        }
                    }
                    syn::Fields::Named(fields) => {
                        let names: Vec<_> = fields.named.iter().map(|f| f.ident.as_ref().unwrap()).collect();
                        quote! {
                            Self::#var_ident { #(ref #names),* } => {
                                ::rivex_extract::response::into_response::IntoResponse::into_response((
                                    ::rivex_http::StatusCode::from_u16(#status_code).unwrap_or(::rivex_http::StatusCode::INTERNAL_SERVER_ERROR),
                                    format!("{}: {:?}", stringify!(#var_ident), (#(#names),*))
                                ))
                            }
                        }
                    }
                }
            });

            quote! {
                impl ::rivex_extract::response::into_response::IntoResponse for #name {
                    fn into_response(self) -> ::rivex_http::RivexResponse {
                        match self {
                            #(#arms),*
                        }
                    }
                }
            }
        }
        syn::Data::Struct(_) => {
            quote! {
                impl ::rivex_extract::response::into_response::IntoResponse for #name {
                    fn into_response(self) -> ::rivex_http::RivexResponse {
                        ::rivex_extract::response::into_response::IntoResponse::into_response((
                            ::rivex_http::StatusCode::INTERNAL_SERVER_ERROR,
                            format!("{:?}", self)
                        ))
                    }
                }
            }
        }
        syn::Data::Union(_) => syn::Error::new_spanned(&name, "Unions are not supported for IntoResponse derive")
            .to_compile_error(),
    };

    TokenStream::from(expanded)
}
