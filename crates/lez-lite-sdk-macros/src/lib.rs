use proc_macro::TokenStream;
use quote::{format_ident, quote};
use syn::{
    parse_macro_input, Attribute, FnArg, Ident, Item, ItemFn, ItemMod, Pat, PatIdent, Type,
};

#[proc_macro_attribute]
pub fn function(_attr: TokenStream, item: TokenStream) -> TokenStream {
    item
}

#[proc_macro_attribute]
pub fn program(_attr: TokenStream, item: TokenStream) -> TokenStream {
    let mut module = parse_macro_input!(item as ItemMod);
    let Some((brace, items)) = module.content.take() else {
        return quote! {
            compile_error!("lez_lite_sdk::program requires an inline module");
            #module
        }
        .into();
    };

    let mut handlers = Vec::new();
    let mut cleaned_items = Vec::new();

    for item in items {
        match item {
            Item::Fn(mut func) if has_function_attr(&func.attrs) => {
                func.attrs.retain(|attr| !is_function_attr(attr));
                handlers.push(func.clone());
                cleaned_items.push(Item::Fn(func));
            }
            other => cleaned_items.push(other),
        }
    }

    let generated = generate_router(&handlers);
    module.content = Some((brace, {
        let mut all = cleaned_items;
        all.extend(generated);
        all
    }));

    quote!(#module).into()
}

fn has_function_attr(attrs: &[Attribute]) -> bool {
    attrs.iter().any(is_function_attr)
}

fn is_function_attr(attr: &Attribute) -> bool {
    attr.path()
        .segments
        .last()
        .map(|segment| segment.ident == "function")
        .unwrap_or(false)
}

fn generate_router(handlers: &[ItemFn]) -> Vec<Item> {
    let mut arms = Vec::new();
    let mut encoders = Vec::new();
    let mut cpi_builders = Vec::new();
    let mut constants = Vec::new();

    for (index, func) in handlers.iter().enumerate() {
        let discriminant = index as u8;
        let fn_name = &func.sig.ident;
        let const_name = format_ident!("{}_DISCRIMINANT", fn_name.to_string().to_uppercase());
        let encode_name = format_ident!("encode_{}", fn_name);
        let cpi_name = format_ident!("cpi_{}", fn_name);

        let args = function_args(func);
        let decoded_args: Vec<_> = args
            .iter()
            .filter(|arg| !arg.is_accounts)
            .map(|arg| {
                let name = &arg.name;
                let ty = &arg.ty;
                quote! {
                    let #name: #ty = <#ty as ::lez_lite_sdk::Decode>::decode(&mut __cursor)?;
                }
            })
            .collect();
        let call_args: Vec<_> = args
            .iter()
            .map(|arg| {
                let name = &arg.name;
                if arg.is_accounts {
                    quote!(__accounts)
                } else {
                    quote!(#name)
                }
            })
            .collect();
        let encode_params: Vec<_> = args
            .iter()
            .filter(|arg| !arg.is_accounts)
            .map(|arg| {
                let name = &arg.name;
                let ty = &arg.ty;
                quote!(#name: #ty)
            })
            .collect();
        let encode_calls: Vec<_> = args
            .iter()
            .filter(|arg| !arg.is_accounts)
            .map(|arg| {
                let name = &arg.name;
                quote!(::lez_lite_sdk::Encode::encode(&#name, &mut __data);)
            })
            .collect();
        let encode_arg_names = encode_param_names(&args);

        constants.push(quote! {
            pub const #const_name: u8 = #discriminant;
        });
        arms.push(quote! {
            #discriminant => {
                #(#decoded_args)*
                ::lez_lite_sdk::reject_trailing(__cursor)?;
                #fn_name(#(#call_args),*)
            }
        });
        encoders.push(quote! {
            pub fn #encode_name(#(#encode_params),*) -> ::std::vec::Vec<u8> {
                let mut __data = ::std::vec::Vec::new();
                __data.push(#discriminant);
                #(#encode_calls)*
                __data
            }
        });
        cpi_builders.push(quote! {
            pub fn #cpi_name(
                program_id: ::lez_lite_sdk::ProgramId,
                accounts: ::std::vec::Vec<::lez_lite_sdk::AccountMeta>,
                #(#encode_params),*
            ) -> ::lez_lite_sdk::Instruction {
                ::lez_lite_sdk::Instruction {
                    program_id,
                    accounts,
                    data: #encode_name(#(#encode_arg_names),*),
                }
            }
        });
    }

    let tokens = quote! {
        #(#constants)*
        #(#encoders)*
        #(#cpi_builders)*

        pub fn dispatch(
            __input: &[u8],
            __accounts: &mut [::lez_lite_sdk::AccountInfo],
        ) -> ::lez_lite_sdk::ProgramResult {
            let Some((&__discriminant, mut __cursor)) = __input.split_first() else {
                return Err(::lez_lite_sdk::ProgramError::EmptyInstruction);
            };

            match __discriminant {
                #(#arms,)*
                other => Err(::lez_lite_sdk::ProgramError::UnknownInstruction {
                    discriminant: other,
                }),
            }
        }
    };

    syn::parse2::<ItemMod>(quote! { mod __lez_lite_generated { #tokens } })
        .expect("generated module parses")
        .content
        .expect("generated module has content")
        .1
}

fn encode_param_names(args: &[HandlerArg]) -> Vec<Ident> {
    args.iter()
        .filter(|arg| !arg.is_accounts)
        .map(|arg| arg.name.clone())
        .collect()
}

#[derive(Clone)]
struct HandlerArg {
    name: Ident,
    ty: Type,
    is_accounts: bool,
}

fn function_args(func: &ItemFn) -> Vec<HandlerArg> {
    func.sig
        .inputs
        .iter()
        .filter_map(|arg| match arg {
            FnArg::Receiver(_) => None,
            FnArg::Typed(pat_ty) => {
                let name = match &*pat_ty.pat {
                    Pat::Ident(PatIdent { ident, .. }) => ident.clone(),
                    _ => format_ident!("__unsupported_pattern"),
                };
                let ty = (*pat_ty.ty).clone();
                let is_accounts = quote!(#ty).to_string().contains("AccountInfo");
                Some(HandlerArg {
                    name,
                    ty,
                    is_accounts,
                })
            }
        })
        .collect()
}
