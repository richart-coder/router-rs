use proc_macro::TokenStream;
use quote::quote;
use syn::{parse_macro_input, ItemFn, LitStr};

fn generate_http_method_macro(method: &str, attr: TokenStream, item: TokenStream) -> TokenStream {
    let path_lit = parse_macro_input!(attr as LitStr);
    let path_str = path_lit.value();
    let input = parse_macro_input!(item as ItemFn);
    let fn_name = &input.sig.ident;

    let register_fn_name = syn::Ident::new(&format!("register_{}", fn_name), fn_name.span());
    let auto_register_fn_name =
        syn::Ident::new(&format!("__auto_register_{}", fn_name), fn_name.span());

    let method_enum = match method {
        "GET" => quote! { crate::router::RequestMethod::GET },
        "POST" => quote! { crate::router::RequestMethod::POST },
        "PUT" => quote! { crate::router::RequestMethod::PUT },
        "DELETE" => quote! { crate::router::RequestMethod::DELETE },
        _ => panic!("Unsupported HTTP method: {}", method),
    };

    let expanded = quote! {
        #input

        fn #register_fn_name() {
            let handler = |req: &crate::router::Request| -> crate::router::Response {
                #fn_name(req)
            };

            crate::router::add_route(
                #method_enum,
                #path_str,
                Box::new(handler),
            );
        }

        #[::ctor::ctor]
        fn #auto_register_fn_name() {
            #register_fn_name();
        }
    };

    TokenStream::from(expanded)
}

#[proc_macro_attribute]
pub fn get(attr: TokenStream, item: TokenStream) -> TokenStream {
    generate_http_method_macro("GET", attr, item)
}

#[proc_macro_attribute]
pub fn post(attr: TokenStream, item: TokenStream) -> TokenStream {
    generate_http_method_macro("POST", attr, item)
}

#[proc_macro_attribute]
pub fn put(attr: TokenStream, item: TokenStream) -> TokenStream {
    generate_http_method_macro("PUT", attr, item)
}

#[proc_macro_attribute]
pub fn delete(attr: TokenStream, item: TokenStream) -> TokenStream {
    generate_http_method_macro("DELETE", attr, item)
}
