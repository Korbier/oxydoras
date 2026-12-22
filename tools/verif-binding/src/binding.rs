//! Lecture des sources Rust du binding avec `syn`, sans les compiler.
//!
//! On lit tous les fichiers `.rs` du dossier, y compris ceux qu'aucun `mod` ne déclare : un
//! binding incomplet reste donc vérifiable.

use std::collections::HashMap;
use std::path::Path;
use syn::ext::IdentExt;
use syn::parse::{Parse, ParseStream};
use syn::spanned::Spanned;
use syn::visit::{self, Visit};
use syn::{Attribute, Expr, ExprLit, Fields, Item, Lit, Member, Type, UseTree};

#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Location {
    pub file: String,
    pub line: usize,
}

pub struct Field {
    pub name: Option<String>,
    pub ty: Type,
    pub at: Location,
}

#[derive(Default, Clone, Copy, PartialEq)]
pub struct Repr {
    pub c: bool,
    pub transparent: bool,
}

pub enum Shape {
    Struct(Vec<Field>),
    Union(Vec<Field>),
    /// `bitflags!` ou `enum` Rust : un entier, avec son type.
    Integer(Type),
    Alias(Type),
}

pub struct TypeDef {
    pub name: String,
    pub module: Vec<String>,
    pub at: Location,
    pub repr: Repr,
    pub shape: Shape,
}

pub struct ConstDef {
    pub name: String,
    /// Type auquel la constante est associée (`impl VkFormat { const ... }`).
    pub owner: Option<String>,
    pub module: Vec<String>,
    pub ty: Option<Type>,
    pub value: Expr,
    pub at: Location,
}

/// Lien entre un nom de fonction Vulkan (`b"vkCreateImage\0"`) et le type Rust qui la reçoit.
pub struct Load {
    pub symbol: String,
    pub ty: Type,
    pub module: Vec<String>,
    pub at: Location,
}

/// Affectation de `s_type` dans une expression `VkXxx { s_type: ..., .. }`.
pub struct StructureTypeInit {
    pub structure: String,
    pub constant: String,
    pub at: Location,
}

pub struct ConstFn {
    pub params: Vec<String>,
    pub body: Expr,
}

#[derive(Default)]
pub struct Binding {
    pub types: Vec<TypeDef>,
    pub constants: Vec<ConstDef>,
    pub loads: Vec<Load>,
    pub structure_types: Vec<StructureTypeInit>,
    pub const_fns: HashMap<String, ConstFn>,
    /// Par module : nom local vers chemin complet, d'après les `use`.
    imports: HashMap<(Vec<String>, String), Vec<String>>,
    /// Chargements vus dans un littéral de structure, à relier au type du champ.
    field_loads: Vec<FieldLoad>,
}

struct FieldLoad {
    structure: String,
    module: Vec<String>,
    field: String,
    symbol: String,
    at: Location,
}

impl Binding {
    /// `label` est le préfixe des chemins affichés, relatif à la racine du dépôt.
    pub fn read_dir(dir: &Path, label: &str) -> Result<Binding, String> {
        let mut binding = Binding::default();
        binding.visit_dir(dir, label.trim_end_matches('/'), &mut Vec::new())?;
        binding.resolve_field_loads();
        Ok(binding)
    }

    fn visit_dir(&mut self, dir: &Path, label: &str, module: &mut Vec<String>) -> Result<(), String> {
        let read_error = |e: std::io::Error| format!("{} : {e}", dir.display());
        let mut entries: Vec<_> =
            std::fs::read_dir(dir).map_err(read_error)?.collect::<Result<_, _>>().map_err(read_error)?;
        entries.sort_by_key(|entry| entry.file_name());

        for entry in entries {
            let path = entry.path();
            let file_name = entry.file_name().to_string_lossy().into_owned();
            let file_label = format!("{label}/{file_name}");
            if path.is_dir() {
                module.push(file_name);
                self.visit_dir(&path, &file_label, module)?;
                module.pop();
            } else if let Some(stem) = file_name.strip_suffix(".rs") {
                let source = std::fs::read_to_string(&path).map_err(read_error)?;
                let mut file_module = module.clone();
                if !matches!(stem, "mod" | "lib") {
                    file_module.push(stem.to_string());
                }
                self.add_source(&source, &file_label, file_module)?;
            }
        }
        Ok(())
    }

    pub fn add_source(&mut self, source: &str, file: &str, module: Vec<String>) -> Result<(), String> {
        let syntax = syn::parse_file(source)
            .map_err(|e| format!("{file}:{} : syntaxe Rust invalide : {e}", e.span().start().line))?;
        let mut reader = Reader { binding: self, file, module, self_type: None };
        reader.visit_file(&syntax);
        Ok(())
    }

    /// Relie chaque chargement au type déclaré du champ qui le reçoit.
    pub fn resolve_field_loads(&mut self) {
        for load in std::mem::take(&mut self.field_loads) {
            let ty = self.find_type(&load.module, &load.structure).and_then(|def| match &def.shape {
                Shape::Struct(fields) => fields
                    .iter()
                    .find(|f| f.name.as_ref() == Some(&load.field))
                    .map(|f| (unwrap_generic(&f.ty).clone(), def.module.clone())),
                _ => None,
            });
            if let Some((ty, module)) = ty {
                self.loads.push(Load { symbol: load.symbol, ty, module, at: load.at });
            }
        }
    }

    /// Cherche un type par son nom, vu depuis `module`. Plusieurs modules peuvent déclarer le même
    /// nom : on suit alors les `use`, puis on préfère la définition la plus proche.
    pub fn find_type(&self, module: &[String], name: &str) -> Option<&TypeDef> {
        let import = self.imports.get(&(module.to_vec(), name.to_string()));
        let (target_name, target_module) = match import {
            Some(path) => (path.last()?.as_str(), &path[..path.len() - 1]),
            None => (name, module),
        };
        let common_suffix = |def: &&TypeDef| {
            let pairs = def.module.iter().rev().zip(target_module.iter().rev());
            pairs.take_while(|(a, b)| a == b).count()
        };
        self.types.iter().filter(|def| def.name == target_name).max_by_key(common_suffix)
    }
}

struct Reader<'b> {
    binding: &'b mut Binding,
    file: &'b str,
    module: Vec<String>,
    self_type: Option<String>,
}

impl Reader<'_> {
    fn at(&self, node: &impl Spanned) -> Location {
        Location { file: self.file.to_string(), line: node.span().start().line }
    }

    fn fields(&self, fields: &Fields) -> Vec<Field> {
        fields
            .iter()
            .filter(|field| last_segment(&field.ty).as_deref() != Some("PhantomData"))
            .map(|field| Field {
                name: field.ident.as_ref().map(|i| i.to_string()),
                ty: field.ty.clone(),
                at: match &field.ident {
                    Some(ident) => self.at(ident),
                    None => self.at(&field.ty),
                },
            })
            .collect()
    }

    fn add_type(&mut self, name: &syn::Ident, attrs: &[Attribute], shape: Shape) {
        let def = TypeDef {
            name: name.to_string(),
            module: self.module.clone(),
            at: self.at(name),
            repr: read_repr(attrs).0,
            shape,
        };
        self.binding.types.push(def);
    }

    fn add_const(&mut self, name: &syn::Ident, owner: Option<String>, ty: Option<Type>, value: Expr) {
        let at = self.at(name);
        let module = self.module.clone();
        self.binding.constants.push(ConstDef { name: name.to_string(), owner, module, ty, value, at });
    }

    fn add_imports(&mut self, tree: &UseTree, path: &mut Vec<String>) {
        let mut add = |local: String, path: Vec<String>| {
            self.binding.imports.insert((self.module.clone(), local), path);
        };
        match tree {
            UseTree::Path(node) => {
                path.push(node.ident.to_string());
                self.add_imports(&node.tree, path);
                path.pop();
            }
            UseTree::Name(node) => {
                let name = node.ident.to_string();
                add(name.clone(), [path.as_slice(), &[name]].concat());
            }
            UseTree::Rename(node) => {
                add(node.rename.to_string(), [path.as_slice(), &[node.ident.to_string()]].concat());
            }
            UseTree::Group(group) => {
                for tree in &group.items {
                    self.add_imports(tree, path);
                }
            }
            UseTree::Glob(_) => {}
        }
    }

    fn resolve_self(&self, name: String) -> Option<String> {
        if name == "Self" { self.self_type.clone() } else { Some(name) }
    }
}

impl<'ast> Visit<'ast> for Reader<'_> {
    fn visit_item(&mut self, item: &'ast Item) {
        match item {
            Item::Mod(node) => {
                self.module.push(node.ident.to_string());
                visit::visit_item(self, item);
                self.module.pop();
                return;
            }
            Item::Use(node) => self.add_imports(&node.tree, &mut Vec::new()),
            Item::Struct(node) => {
                let shape = Shape::Struct(self.fields(&node.fields));
                self.add_type(&node.ident, &node.attrs, shape);
            }
            Item::Union(node) => {
                let shape = Shape::Union(self.fields(&Fields::Named(node.fields.clone())));
                self.add_type(&node.ident, &node.attrs, shape);
            }
            Item::Enum(node) => {
                // Seul un enum `repr(i32)` ou voisin a une représentation fixe.
                if let Some(integer) = read_repr(&node.attrs).1 {
                    self.add_type(&node.ident, &node.attrs, Shape::Integer(integer));
                    for variant in &node.variants {
                        if let Some((_, value)) = &variant.discriminant {
                            let owner = Some(node.ident.to_string());
                            self.add_const(&variant.ident, owner, None, value.clone());
                        }
                    }
                }
            }
            Item::Type(node) => {
                self.add_type(&node.ident, &node.attrs, Shape::Alias((*node.ty).clone()));
            }
            Item::Const(node) => {
                let (ty, value) = ((*node.ty).clone(), (*node.expr).clone());
                self.add_const(&node.ident, None, Some(ty), value);
            }
            Item::Fn(node) if node.sig.constness.is_some() => {
                if let [syn::Stmt::Expr(body, None)] = node.block.stmts.as_slice() {
                    let params = node.sig.inputs.iter().filter_map(|input| match input {
                        syn::FnArg::Typed(arg) => match &*arg.pat {
                            syn::Pat::Ident(pat) => Some(pat.ident.to_string()),
                            _ => None,
                        },
                        syn::FnArg::Receiver(_) => None,
                    });
                    let const_fn = ConstFn { params: params.collect(), body: body.clone() };
                    self.binding.const_fns.insert(node.sig.ident.to_string(), const_fn);
                }
            }
            Item::Impl(node) => {
                let previous = std::mem::replace(&mut self.self_type, last_segment(&node.self_ty));
                visit::visit_item(self, item);
                self.self_type = previous;
                return;
            }
            Item::Macro(node) if node.mac.path.is_ident("bitflags") => {
                match node.mac.parse_body::<BitflagsBody>() {
                    Ok(body) => {
                        for flags in body.0 {
                            let owner = flags.name.to_string();
                            self.add_type(&flags.name, &flags.attrs, Shape::Integer(flags.ty));
                            for (name, value) in flags.constants {
                                self.add_const(&name, Some(owner.clone()), None, value);
                            }
                        }
                    }
                    Err(e) => eprintln!("{}:{} : bitflags! non lu : {e}", self.file, self.at(node).line),
                }
            }
            _ => {}
        }
        visit::visit_item(self, item);
    }

    fn visit_impl_item_const(&mut self, node: &'ast syn::ImplItemConst) {
        let owner = self.self_type.clone();
        self.add_const(&node.ident, owner, Some(node.ty.clone()), node.expr.clone());
    }

    fn visit_expr_struct(&mut self, node: &'ast syn::ExprStruct) {
        let name = node.path.segments.last().map(|s| s.ident.to_string());
        if let Some(structure) = name.and_then(|name| self.resolve_self(name)) {
            for field in &node.fields {
                let Member::Named(field_name) = &field.member else { continue };
                let at = self.at(field_name);
                if let (true, Expr::Path(path)) = (field_name == "s_type", &field.expr) {
                    let constant = path.path.segments.last().map(|s| s.ident.to_string());
                    self.binding.structure_types.push(StructureTypeInit {
                        structure: structure.clone(),
                        constant: constant.unwrap_or_default(),
                        at,
                    });
                } else if let Some(symbol) = find_symbol(&field.expr) {
                    self.binding.field_loads.push(FieldLoad {
                        structure: structure.clone(),
                        module: self.module.clone(),
                        field: field_name.to_string(),
                        symbol,
                        at,
                    });
                }
            }
        }
        visit::visit_expr_struct(self, node);
    }

    /// `loader.get::<VkCreateImage>(b"vkCreateImage\0")` : le type est écrit sur place.
    fn visit_expr_method_call(&mut self, node: &'ast syn::ExprMethodCall) {
        if let Some(generics) = &node.turbofish
            && let Some(syn::GenericArgument::Type(ty)) = generics.args.first()
            && !matches!(ty, Type::Infer(_))
            && let Some(symbol) = node.args.iter().find_map(symbol_literal)
        {
            let at = self.at(&node.method);
            let module = self.module.clone();
            self.binding.loads.push(Load { symbol, ty: ty.clone(), module, at });
        }
        visit::visit_expr_method_call(self, node);
    }
}

/// Type contenu dans une enveloppe à un seul paramètre : `VkDeviceFn<VkCmdDraw>` donne `VkCmdDraw`.
fn unwrap_generic(ty: &Type) -> &Type {
    if let Type::Path(path) = ty
        && let Some(syn::PathArguments::AngleBracketed(generics)) = path.path.segments.last().map(|s| &s.arguments)
        && generics.args.len() == 1
        && let Some(syn::GenericArgument::Type(inner)) = generics.args.first()
    {
        return inner;
    }
    ty
}

/// Dernier segment d'un chemin de type : `a::b::VkFoo<'x>` donne `VkFoo`.
pub fn last_segment(ty: &Type) -> Option<String> {
    match ty {
        Type::Path(path) => path.path.segments.last().map(|s| s.ident.to_string()),
        _ => None,
    }
}

fn read_repr(attrs: &[Attribute]) -> (Repr, Option<Type>) {
    let (mut repr, mut integer) = (Repr::default(), None);
    for attr in attrs.iter().filter(|a| a.path().is_ident("repr")) {
        let _ = attr.parse_nested_meta(|meta| {
            if meta.path.is_ident("C") {
                repr.c = true;
            } else if meta.path.is_ident("transparent") {
                repr.transparent = true;
            } else if let Some(ident) = meta.path.get_ident()
                && !matches!(ident.to_string().as_str(), "align" | "packed")
            {
                integer = Some(syn::parse_quote!(#ident));
            }
            // `align(8)`, `packed(4)` : on consomme l'argument sans l'interpréter.
            if meta.input.peek(syn::token::Paren) {
                let content;
                syn::parenthesized!(content in meta.input);
                content.parse::<proc_macro2::TokenStream>()?;
            }
            Ok(())
        });
    }
    (repr, integer)
}

fn symbol_literal(expr: &Expr) -> Option<String> {
    let Expr::Lit(ExprLit { lit, .. }) = expr else { return None };
    let bytes = match lit {
        Lit::ByteStr(text) => text.value(),
        Lit::CStr(text) => text.value().into_bytes(),
        Lit::Str(text) => text.value().into_bytes(),
        _ => return None,
    };
    let text = String::from_utf8(bytes).ok()?;
    let name = text.trim_end_matches('\0');
    let is_command = name.strip_prefix("vk")?.starts_with(|c: char| c.is_ascii_uppercase());
    is_command.then(|| name.to_string())
}

/// Premier nom de fonction Vulkan cité dans une expression, quelle que soit la façon de charger.
fn find_symbol(expr: &Expr) -> Option<String> {
    struct Finder(Option<String>);
    impl<'ast> Visit<'ast> for Finder {
        fn visit_expr(&mut self, expr: &'ast Expr) {
            if self.0.is_none() {
                self.0 = symbol_literal(expr);
                visit::visit_expr(self, expr);
            }
        }
        // Une structure imbriquée fait l'objet de sa propre visite.
        fn visit_expr_struct(&mut self, _: &'ast syn::ExprStruct) {}
    }
    let mut finder = Finder(None);
    finder.visit_expr(expr);
    finder.0
}

/// Contenu d'un `bitflags! { ... }`, que `syn` ne sait pas lire seul.
struct BitflagsBody(Vec<BitflagsStruct>);

struct BitflagsStruct {
    attrs: Vec<Attribute>,
    name: syn::Ident,
    ty: Type,
    constants: Vec<(syn::Ident, Expr)>,
}

impl Parse for BitflagsBody {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let mut structs = Vec::new();
        while !input.is_empty() {
            let attrs = input.call(Attribute::parse_outer)?;
            input.parse::<syn::Visibility>()?;
            if input.peek(syn::Token![impl]) {
                input.parse::<syn::Token![impl]>()?;
            } else {
                input.parse::<syn::Token![struct]>()?;
            }
            let name = input.parse()?;
            input.parse::<syn::Token![:]>()?;
            let ty = input.parse()?;
            let body;
            syn::braced!(body in input);
            let mut constants = Vec::new();
            while !body.is_empty() {
                body.call(Attribute::parse_outer)?;
                body.parse::<syn::Token![const]>()?;
                // `const _ = !0;` autorise les bits inconnus : rien à comparer.
                let name = body.call(syn::Ident::parse_any)?;
                body.parse::<syn::Token![=]>()?;
                let value = body.parse()?;
                body.parse::<syn::Token![;]>()?;
                if name != "_" {
                    constants.push((name, value));
                }
            }
            structs.push(BitflagsStruct { attrs, name, ty, constants });
        }
        Ok(BitflagsBody(structs))
    }
}
