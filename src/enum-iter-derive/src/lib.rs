extern crate proc_macro;

use proc_macro::TokenStream;
use quote::quote;
use syn;

#[proc_macro_derive(EnumIter)]
pub fn enum_iter_derive(input: TokenStream) -> TokenStream {
    let ast = syn::parse(input).unwrap();
    impl_enum_iter(&ast)
}

fn impl_enum_iter(ast: &syn::DeriveInput) -> TokenStream {
    let name = &ast.ident;
    
    let variants = if let syn::Data::Enum(ref data_enum) = ast.data {
        &data_enum.variants
    } else {
        panic!("EnumIter can only be applied to enums");
    };

    // Collect variant names
    let variant_idents: Vec<_> = variants.iter().map(|v| &v.ident).collect();

    // Generate the iterator implementation
    let gen = quote! {
        impl #name {
            pub fn iter() -> impl Iterator<Item = #name> {
                [#(Self::#variant_idents),*].into_iter()
            }
            
            pub fn display_name(&self) -> &'static str {
                match self {
                    #(Self::#variant_idents => stringify!(#variant_idents),)*
                }
            }
        }
    };
    gen.into()
}

