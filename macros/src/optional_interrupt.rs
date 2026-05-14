// Portions of this file are adapted from cortex-m-rt:
// https://github.com/rust-embedded/cortex-m/blob/master/cortex-m-rt/macros/src/lib.rs
//
// SPDX-License-Identifier: MIT
//
// Copyright (c) 2016 Jorge Aparicio
// Copyright (c) 2016-2026 The Embedded Devices Working Group Developers
// Copyright (c) 2026 Infineon Technologies AG, or an affiliate of Infineon Technologies AG
//
// Permission is hereby granted, free of charge, to any
// person obtaining a copy of this software and associated
// documentation files (the "Software"), to deal in the
// Software without restriction, including without
// limitation the rights to use, copy, modify, merge,
// publish, distribute, sublicense, and/or sell copies of
// the Software, and to permit persons to whom the Software
// is furnished to do so, subject to the following
// conditions:
//
// The above copyright notice and this permission notice
// shall be included in all copies or substantial portions
// of the Software.
//
// THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF
// ANY KIND, EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED
// TO THE WARRANTIES OF MERCHANTABILITY, FITNESS FOR A
// PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT
// SHALL THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY
// CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION
// OF CONTRACT, TORT OR OTHERWISE, ARISING FROM, OUT OF OR
// IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER
// DEALINGS IN THE SOFTWARE.

use proc_macro::TokenStream;
use proc_macro2::Span;
use quote::quote;
use std::borrow::Cow;
use std::collections::{HashMap, HashSet, VecDeque};
use std::iter;
use syn::ext::IdentExt;
use syn::{
    AttrStyle, Attribute, FnArg, Ident, Item, ItemFn, ItemStatic, Lit, LitStr, Path, ReturnType,
    Stmt, Type,
    parse::{self, Parse},
    spanned::Spanned,
};

pub fn optional_interrupt(args: TokenStream, input: TokenStream) -> TokenStream {
    let mut f: ItemFn = syn::parse(input).expect("`#[interrupt]` must be applied to a function");

    let interrupt_name = if args.is_empty() {
        f.sig.ident.to_string()
    } else {
        syn::parse::<InterruptFormatString>(args)
            .unwrap()
            .format()
            .unwrap()
    };
    let interrupt_ident = Ident::new(&interrupt_name, f.sig.ident.span());

    // XXX should we blacklist other attributes?

    let valid_signature = f.sig.constness.is_none()
        && f.sig.abi.is_none()
        && f.sig.inputs.is_empty()
        && f.sig.generics.params.is_empty()
        && f.sig.generics.where_clause.is_none()
        && f.sig.variadic.is_none()
        && match f.sig.output {
            ReturnType::Default => true,
            ReturnType::Type(_, ref ty) => match **ty {
                Type::Tuple(ref tuple) => tuple.elems.is_empty(),
                Type::Never(..) => true,
                _ => false,
            },
        };

    if !valid_signature {
        return parse::Error::new(
            f.span(),
            "`#[interrupt]` handlers must have signature `[unsafe] fn() [-> !]`",
        )
        .to_compile_error()
        .into();
    }

    let (statics, stmts) = match extract_static_muts(f.block.stmts.iter().cloned()) {
        Err(e) => return e.to_compile_error().into(),
        Ok(x) => x,
    };

    f.sig.inputs.extend(statics.iter().map(|statik| {
        let ident = &statik.ident;
        let ty = &statik.ty;
        let attrs = &statik.attrs;
        syn::parse::<FnArg>(quote!(#[allow(non_snake_case)] #(#attrs)* #ident: &mut #ty).into())
            .unwrap()
    }));
    f.block.stmts = iter::once(
        syn::parse2(quote! {{
            // Check that this interrupt actually exists
            crate::die::interrupt::#interrupt_ident;
        }})
        .unwrap(),
    )
    .chain(stmts)
    .collect();

    let reference_ident = Ident::new(&format!("{}_reference", f.sig.ident), Span::call_site());
    let tramp_ident = Ident::new(&format!("{}_trampoline", f.sig.ident), Span::call_site());
    let handler_ident = &f.sig.ident;

    let resource_args = statics
        .iter()
        .map(|statik| {
            let (ref cfgs, ref attrs) = extract_cfgs(statik.attrs.clone());
            let ident = &statik.ident;
            let ty = &statik.ty;
            let expr = &statik.expr;
            quote! {
                #(#cfgs)*
                {
                    #(#attrs)*
                    static mut #ident: #ty = #expr;
                    unsafe { &mut #ident }
                }
            }
        })
        .collect::<Vec<_>>();

    if let Err(error) = check_attr_whitelist(&f.attrs, WhiteListCaller::Interrupt) {
        return error;
    }

    let (ref cfgs, ref attrs) = extract_cfgs(f.attrs.clone());

    let vis = &f.vis;

    let export = format!(".globl {interrupt_name}");
    let label = format!("{interrupt_name}:");
    quote!(
        #[allow(clippy::extra_unused_type_parameters)]
        #[inline(never)]
        #vis unsafe fn #reference_ident<T>() {
            ::core::arch::asm!(
                ".ifndef _exported_{tramp_ident}",
                "   .set _exported_{tramp_ident}, 1",
                "   .pushsection .text.{tramp_ident}, \"axG\", %progbits, {tramp_ident}, comdat",
                #export,
                "   .thumb_func",
                #label,
                "   b {tramp_ident}",
                "   .popsection",
                ".endif",
                options(nomem, nostack),
                tramp_ident = sym #tramp_ident,
            )
        }

        #(#cfgs)*
        #(#attrs)*
        #[doc(hidden)]
        #[allow(non_snake_case)]
        unsafe extern "C" fn #tramp_ident() {
            #[allow(static_mut_refs)]
            #handler_ident(
                #(#resource_args),*
            )
        }

        #[allow(non_snake_case)]
        #f
    )
    .into()
}

pub fn require_interrupt(item: TokenStream) -> TokenStream {
    let mut path: Path = syn::parse(item).expect("expected a path to a function");
    let func = path
        .segments
        .last_mut()
        .expect("expected a path to a function");
    func.ident = Ident::new(&(func.ident.to_string() + "_reference"), func.ident.span());

    quote! {
        unsafe { ::core::arch::asm!("/* {} */", sym #path::<()>, options(nomem, nostack)); }
    }
    .into()
}

/// Extracts `static mut` vars from the beginning of the given statements
fn extract_static_muts(
    stmts: impl IntoIterator<Item = Stmt>,
) -> Result<(Vec<ItemStatic>, Vec<Stmt>), parse::Error> {
    let mut istmts = stmts.into_iter();

    let mut seen = HashSet::new();
    let mut statics = vec![];
    let mut stmts = vec![];
    for stmt in istmts.by_ref() {
        match stmt {
            Stmt::Item(Item::Static(var)) => match var.mutability {
                syn::StaticMutability::Mut(_) => {
                    if seen.contains(&var.ident) {
                        return Err(parse::Error::new(
                            var.ident.span(),
                            format!("the name `{}` is defined multiple times", var.ident),
                        ));
                    }

                    seen.insert(var.ident.clone());
                    statics.push(var);
                }
                _ => stmts.push(Stmt::Item(Item::Static(var))),
            },
            _ => {
                stmts.push(stmt);
                break;
            }
        }
    }

    stmts.extend(istmts);

    Ok((statics, stmts))
}

struct InterruptFormatString {
    format: LitStr,
    positional_args: Vec<String>,
    named_args: HashMap<String, String>,
}

impl Parse for InterruptFormatString {
    fn parse(input: parse::ParseStream) -> syn::Result<Self> {
        let mut positional_args = Vec::new();
        let mut named_args = HashMap::new();
        let format = input.parse::<syn::LitStr>()?;

        // Read a list of format args.
        while !input.is_empty() {
            input.parse::<syn::Token!(,)>()?;

            if input.is_empty() {
                break;
            }

            if input.peek(syn::Ident::peek_any) {
                let name = input.parse::<Ident>()?;
                input.parse::<syn::Token!(=)>()?;
                let value = Self::parse_value(input)?;
                if named_args.insert(name.to_string(), value).is_some() {
                    return Err(syn::Error::new_spanned(
                        name.clone(),
                        format!("Duplicate format argument '{name}'"),
                    ));
                }
            } else {
                positional_args.push(Self::parse_value(input)?);
            }
        }

        Ok(InterruptFormatString {
            format,
            positional_args,
            named_args,
        })
    }
}

impl InterruptFormatString {
    fn parse_value(input: parse::ParseStream) -> syn::Result<String> {
        match input.parse::<syn::Lit>()? {
            Lit::Str(lit_str) => Ok(lit_str.value()),
            Lit::Int(lit_int) => Ok(lit_int.base10_parse::<u64>()?.to_string()),
            value => Err(syn::Error::new(
                value.span(),
                "Format argument must be an integer or string literal".to_string(),
            )),
        }
    }

    fn format(self) -> syn::Result<String> {
        let InterruptFormatString {
            format,
            positional_args,
            named_args,
        } = self;

        let mut positional_args = VecDeque::from(positional_args);
        let mut unused_named_args: HashSet<String> = named_args.keys().cloned().collect();
        let span = format.span();
        let format = format.value();
        let mut format = &format[..];
        let mut result = String::new();
        while !format.is_empty() {
            let (c, mut rest) = format.split_at(1);

            match c {
                "{" => {
                    if let Some(r) = rest.strip_prefix('{') {
                        result.push('{');
                        rest = r;
                    } else {
                        let Some((ident, r)) = rest.split_once('}') else {
                            return Err(syn::Error::new(span, "Unclosed { in format string"));
                        };
                        rest = r;
                        let value = if ident.is_empty() {
                            Cow::Owned(positional_args.pop_front().ok_or_else(|| {
                                syn::Error::new(span, "No such positional argument".to_string())
                            })?)
                        } else {
                            let Some(named_arg) = named_args.get(ident) else {
                                return Err(syn::Error::new(
                                    span,
                                    format!("No such named argument '{ident}'"),
                                ));
                            };
                            unused_named_args.remove(ident);
                            Cow::Borrowed(named_arg)
                        };
                        result.push_str(&value);
                    }
                }
                "}" => {
                    if let Some(r) = rest.strip_prefix('}') {
                        result.push('}');
                        rest = r;
                    } else {
                        return Err(syn::Error::new(span, "Unmatched } in format string"));
                    }
                }
                c => {
                    result.push_str(c);
                }
            }
            format = rest;
        }

        Ok(result)
    }
}

fn extract_cfgs(attrs: Vec<Attribute>) -> (Vec<Attribute>, Vec<Attribute>) {
    let mut cfgs = vec![];
    let mut not_cfgs = vec![];

    for attr in attrs {
        if eq(&attr, "cfg") {
            cfgs.push(attr);
        } else {
            not_cfgs.push(attr);
        }
    }

    (cfgs, not_cfgs)
}

enum WhiteListCaller {
    Interrupt,
}

fn check_attr_whitelist(attrs: &[Attribute], caller: WhiteListCaller) -> Result<(), TokenStream> {
    let whitelist = &[
        "doc",
        "link_section",
        "cfg",
        "allow",
        "warn",
        "deny",
        "forbid",
        "cold",
        "naked",
        "expect",
    ];

    'o: for attr in attrs {
        if let Some(attr_name) = get_attr_name(attr)
            && whitelist.contains(&attr_name.as_str())
        {
            continue 'o;
        }

        let err_str = match caller {
            WhiteListCaller::Interrupt => {
                "this attribute is not allowed on an interrupt handler controlled by cortex-m-rt"
            }
        };

        return Err(parse::Error::new(attr.span(), err_str)
            .to_compile_error()
            .into());
    }

    Ok(())
}

/// Returns `true` if `attr.path` matches `name`
fn eq(attr: &Attribute, name: &str) -> bool {
    attr.style == AttrStyle::Outer && attr.path().is_ident(name)
}

fn get_attr_name(attr: &Attribute) -> Option<String> {
    if !matches!(attr.style, AttrStyle::Outer) {
        return None;
    }

    let name = attr.path().get_ident().map(|x| x.to_string());

    // In Rust 2024 edition, link_section attribute must be marked as unsafe.
    // So, in the case, check the inner content of `#[unsafe(...)]`.
    match &name {
        Some(name) if name == "unsafe" => {
            if let Ok(inner_meta) = attr.parse_args::<syn::Meta>() {
                inner_meta.path().get_ident().map(|x| x.to_string())
            } else {
                None
            }
        }
        _ => name,
    }
}
