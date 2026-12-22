//! Comparaison du binding au registre.
//!
//! Le binding ne déclare que ce dont le moteur a besoin : on vérifie ce qui est présent, et on ne
//! signale jamais ce qui manque.

use crate::binding::{Binding, ConstDef, Field, Load, Location, Shape, TypeDef, last_segment};
use crate::registry::{CType, Constant, Kind, Member, Registry, Signature};
use serde::Deserialize;
use std::collections::{HashMap, HashSet};
use syn::{BinOp, Expr, Lit, ReturnType, Type, UnOp};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Severity {
    /// Non conforme : fait échouer la vérification.
    Error,
    /// À regarder, sans danger pour les échanges avec Vulkan.
    Warning,
}

#[derive(Debug, PartialEq)]
pub struct Issue {
    pub severity: Severity,
    pub at: Location,
    pub element: String,
    pub message: String,
}

#[derive(Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Config {
    #[serde(default)]
    pub types: HashMap<String, String>,
    #[serde(default)]
    pub constantes: HashMap<String, String>,
    #[serde(default, rename = "exception")]
    pub exceptions: Vec<Exception>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Exception {
    pub element: String,
    pub raison: String,
}

#[derive(Default)]
pub struct Report {
    pub issues: Vec<Issue>,
    pub structures: usize,
    pub constants: usize,
    pub functions: usize,
}

/// Un type Rust, une fois ses alias et ses `use` résolus.
#[derive(Debug, Clone, PartialEq)]
enum RustType {
    /// `u32`, `f32`, `c_char`... et `()` pour `c_void`.
    Scalar(String),
    Ptr {
        is_const: bool,
        to: Box<RustType>,
    },
    Array(Box<RustType>, Option<i128>),
    Fn(Box<RustSignature>),
    Handle {
        dispatchable: bool,
    },
    Named {
        name: String,
        vulkan: Option<String>,
        inner: Option<Box<RustType>>,
    },
    Unknown(String),
}

#[derive(Debug, Clone, PartialEq)]
struct RustSignature {
    params: Vec<(Option<String>, RustType)>,
    ret: Option<RustType>,
    is_system: bool,
}

impl RustType {
    /// L'entier ou le flottant réellement transmis, à travers les types enveloppes.
    fn scalar(&self) -> Option<&str> {
        match self {
            RustType::Scalar(name) => Some(name),
            RustType::Named { inner: Some(inner), .. } => inner.scalar(),
            _ => None,
        }
    }

    /// Retire les enveloppes `repr(transparent)`.
    fn unwrapped(&self) -> &RustType {
        match self {
            RustType::Named { inner: Some(inner), .. } => inner.unwrapped(),
            _ => self,
        }
    }
}

impl std::fmt::Display for RustType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            RustType::Scalar(name) if name == "()" => write!(f, "c_void"),
            RustType::Scalar(name) | RustType::Unknown(name) => write!(f, "{name}"),
            RustType::Ptr { is_const: true, to } => write!(f, "*const {to}"),
            RustType::Ptr { is_const: false, to } => write!(f, "*mut {to}"),
            RustType::Array(element, Some(len)) => write!(f, "[{element}; {len}]"),
            RustType::Array(element, None) => write!(f, "[{element}; ?]"),
            RustType::Fn(_) => write!(f, "un pointeur de fonction"),
            RustType::Handle { dispatchable: true } => write!(f, "handle « dispatchable »"),
            RustType::Handle { dispatchable: false } => write!(f, "handle « non-dispatchable »"),
            RustType::Named { name, .. } => write!(f, "{name}"),
        }
    }
}

type Mismatch = (Severity, String);

fn error<T>(message: String) -> Result<T, Mismatch> {
    Err((Severity::Error, message))
}

fn warning<T>(message: String) -> Result<T, Mismatch> {
    Err((Severity::Warning, message))
}

pub fn check(registry: &Registry, binding: &Binding, config: &Config) -> Report {
    let mut checker = Checker { registry, binding, config, report: Report::default() };
    for def in &binding.types {
        checker.check_type(def);
    }
    for constant in &binding.constants {
        checker.check_constant(constant);
    }
    checker.check_structure_types();
    checker.check_functions();
    checker.apply_exceptions();

    let mut report = checker.report;
    report.issues.sort_by(|a, b| (a.severity, &a.at).cmp(&(b.severity, &b.at)));
    report
}

struct Checker<'a> {
    registry: &'a Registry,
    binding: &'a Binding,
    config: &'a Config,
    report: Report,
}

impl Checker<'_> {
    fn push(&mut self, severity: Severity, at: &Location, element: &str, message: String) {
        let (at, element) = (at.clone(), element.to_string());
        self.report.issues.push(Issue { severity, at, element, message });
    }

    // ---------------------------------------------------------------- types

    /// Nom Vulkan d'un type Rust, ou `None` s'il n'existe pas dans le registre.
    fn vulkan_name(&self, rust_name: &str) -> Option<String> {
        let name = self.config.types.get(rust_name).map_or(rust_name, |name| name);
        [name.to_string(), format!("Vk{name}")]
            .into_iter()
            .map(|candidate| self.registry.canonical(&candidate))
            .find(|candidate| self.registry.kinds.contains_key(candidate))
    }

    fn resolve(&self, module: &[String], ty: &Type) -> RustType {
        self.resolve_at_depth(module, ty, 0)
    }

    fn resolve_at_depth(&self, module: &[String], ty: &Type, depth: u32) -> RustType {
        if depth > 32 {
            return RustType::Unknown("type récursif".into());
        }
        let resolve = |ty: &Type| self.resolve_at_depth(module, ty, depth + 1);
        let pointer = |is_const: bool, to: &Type| RustType::Ptr { is_const, to: Box::new(resolve(to)) };

        match ty {
            Type::Paren(inner) => resolve(&inner.elem),
            Type::Group(inner) => resolve(&inner.elem),
            Type::Ptr(pointer_type) => pointer(is_const_pointer(pointer_type), &pointer_type.elem),
            Type::Reference(reference) => pointer(reference.mutability.is_none(), &reference.elem),
            Type::Array(array) => {
                let len = self.eval(&array.len, &Scope { owner: None, locals: &[], depth: 0 });
                RustType::Array(Box::new(resolve(&array.elem)), len)
            }
            Type::Tuple(tuple) if tuple.elems.is_empty() => RustType::Scalar("()".into()),
            Type::FnPtr(function) => {
                let params = function
                    .inputs
                    .iter()
                    .map(|arg| (arg.name.as_ref().map(|(name, _)| name.to_string()), resolve(&arg.ty)));
                let ret = match &function.output {
                    ReturnType::Default => None,
                    ReturnType::Type(_, ty) => {
                        Some(resolve(ty)).filter(|ty| *ty != RustType::Scalar("()".into()))
                    }
                };
                let is_system = function
                    .abi
                    .as_ref()
                    .and_then(|abi| abi.name.as_ref())
                    .is_some_and(|name| name.value().starts_with("system"));
                RustType::Fn(Box::new(RustSignature { params: params.collect(), ret, is_system }))
            }
            Type::Path(path) => {
                let Some(segment) = path.path.segments.last() else {
                    return RustType::Unknown("?".into());
                };
                let argument = match &segment.arguments {
                    syn::PathArguments::AngleBracketed(args) => args.args.iter().find_map(|arg| match arg {
                        syn::GenericArgument::Type(ty) => Some(ty),
                        _ => None,
                    }),
                    _ => None,
                };
                match (segment.ident.to_string().as_str(), argument) {
                    // `Option<&T>` et `Option<fn>` ont la même représentation que le pointeur seul.
                    ("Option", Some(inner)) => match resolve(inner) {
                        inner @ (RustType::Ptr { .. } | RustType::Fn(_)) => inner,
                        inner => RustType::Unknown(format!("Option<{inner}>")),
                    },
                    ("NonNull", Some(inner)) => pointer(false, inner),
                    ("MaybeUninit" | "UnsafeCell", Some(inner)) => resolve(inner),
                    (name, _) => self.resolve_name(module, name, depth),
                }
            }
            _ => RustType::Unknown("type non reconnu".into()),
        }
    }

    fn resolve_name(&self, module: &[String], name: &str, depth: u32) -> RustType {
        let Some(def) = self.binding.find_type(module, name) else {
            return match name {
                "u8" | "i8" | "u16" | "i16" | "u32" | "i32" | "u64" | "i64" | "f32" | "f64" | "usize"
                | "isize" | "c_char" => RustType::Scalar(name.into()),
                "c_void" => RustType::Scalar("()".into()),
                "c_uchar" => RustType::Scalar("u8".into()),
                "c_int" => RustType::Scalar("i32".into()),
                "c_uint" => RustType::Scalar("u32".into()),
                "c_float" => RustType::Scalar("f32".into()),
                "c_double" => RustType::Scalar("f64".into()),
                // Un type absent des sources mais connu de Vulkan garde son sens.
                _ => match self.vulkan_name(name) {
                    Some(vulkan) => RustType::Named { name: name.into(), vulkan: Some(vulkan), inner: None },
                    None => RustType::Unknown(name.into()),
                },
            };
        };

        match self.config.types.get(name).map(String::as_str) {
            Some("@dispatchable") => return RustType::Handle { dispatchable: true },
            Some("@non-dispatchable") => return RustType::Handle { dispatchable: false },
            _ => {}
        }
        let resolve = |ty| Box::new(self.resolve_at_depth(&def.module, ty, depth + 1));
        let inner = match &def.shape {
            Shape::Alias(ty) => match self.vulkan_name(name) {
                Some(_) => Some(resolve(ty)),
                None => return *resolve(ty),
            },
            Shape::Integer(ty) => Some(resolve(ty)),
            Shape::Struct(fields) if fields.len() == 1 && def.repr.transparent => {
                Some(resolve(&fields[0].ty))
            }
            _ => None,
        };
        RustType::Named { name: name.into(), vulkan: self.vulkan_name(name), inner }
    }

    fn check_type(&mut self, def: &TypeDef) {
        if self.config.types.get(&def.name).is_some_and(|name| name.starts_with('@')) {
            return self.check_handle_type(def);
        }
        let is_ffi = def.repr.c || def.repr.transparent || matches!(def.shape, Shape::Integer(_));
        let Some(vulkan) = self.vulkan_name(&def.name) else {
            if is_ffi {
                let message = "type inconnu de Vulkan, donc non vérifié ; si seul le nom diffère, \
                               ajoute-le à [types] dans verif-binding.toml";
                self.push(Severity::Warning, &def.at, &def.name, message.into());
            }
            return;
        };

        match (&self.registry.kinds[&vulkan], &def.shape) {
            (Kind::Aggregate { is_union, members }, Shape::Struct(fields) | Shape::Union(fields)) => {
                self.report.structures += 1;
                let rust_is_union = matches!(def.shape, Shape::Union(_));
                if rust_is_union != *is_union {
                    let expected = if *is_union { "une union" } else { "une structure" };
                    let message = format!("{vulkan} est {expected} en C");
                    self.push(Severity::Error, &def.at, &def.name, message);
                } else if !def.repr.c {
                    let message = "#[repr(C)] manque : Rust peut réordonner les champs";
                    self.push(Severity::Error, &def.at, &def.name, message.into());
                }
                self.check_fields(def, fields, members, &vulkan);
            }
            (Kind::Aggregate { .. }, Shape::Integer(_)) => {
                let message = format!("{vulkan} est une structure en C, pas un entier");
                self.push(Severity::Error, &def.at, &def.name, message);
            }
            (Kind::Enum { bits }, _) => {
                let resolved = self.resolve_name(&def.module, &def.name, 0);
                self.check_integer(def, &resolved, &format!("un entier de {bits} bits"), |scalar| {
                    is_enum_scalar(scalar, *bits)
                });
            }
            (Kind::Typedef(_), _) => {
                let expected = self.c_scalar(&vulkan).unwrap_or_default();
                let resolved = self.resolve_name(&def.module, &def.name, 0);
                self.check_integer(def, &resolved, &expected, |scalar| scalar == expected);
            }
            // Fonctions : voir check_functions. Handles nommés : vérifiés à chaque usage.
            _ => {}
        }
    }

    fn check_integer(
        &mut self,
        def: &TypeDef,
        resolved: &RustType,
        expected: &str,
        accepts: impl Fn(&str) -> bool,
    ) {
        match resolved.scalar() {
            Some(scalar) if accepts(scalar) => {
                let is_wrapper = !matches!(def.shape, Shape::Alias(_));
                let has_fixed_layout = def.repr.c || def.repr.transparent || is_rust_enum(def);
                if is_wrapper && !has_fixed_layout {
                    let message = "#[repr(transparent)] manque : la représentation n'est pas garantie";
                    self.push(Severity::Error, &def.at, &def.name, message.into());
                }
            }
            Some(scalar) => {
                let message = format!("type {scalar} ; Vulkan attend {expected}");
                self.push(Severity::Error, &def.at, &def.name, message);
            }
            None => {
                let message =
                    format!("Vulkan attend {expected} ; ici ce n'est pas un entier #[repr(transparent)]");
                self.push(Severity::Error, &def.at, &def.name, message);
            }
        }
    }

    fn check_handle_type(&mut self, def: &TypeDef) {
        let is_pointer_sized = match &def.shape {
            Shape::Struct(fields) if fields.len() == 1 && def.repr.transparent => {
                match self.resolve(&def.module, &fields[0].ty) {
                    RustType::Ptr { .. } => true,
                    other => matches!(other.scalar(), Some("u64" | "usize")),
                }
            }
            _ => false,
        };
        if !is_pointer_sized {
            let message = "un handle doit être un pointeur ou un u64 dans un type #[repr(transparent)]";
            self.push(Severity::Error, &def.at, &def.name, message.into());
        }
    }

    fn check_fields(&mut self, def: &TypeDef, fields: &[Field], members: &[Member], vulkan: &str) {
        if fields.len() != members.len() {
            let names: HashSet<_> = fields.iter().filter_map(|f| f.name.as_deref()).map(normalized).collect();
            let missing: Vec<_> =
                members.iter().map(|m| m.name.as_str()).filter(|m| !names.contains(&normalized(m))).collect();
            let hint = match self.lookalike(fields) {
                Some(other) if other != vulkan => format!(" ; ses champs ressemblent à ceux de {other}"),
                _ if missing.is_empty() => String::new(),
                _ => format!(" ; introuvable(s) : {}", missing.join(", ")),
            };
            let message = format!("{} champs au lieu de {}{hint}", fields.len(), members.len());
            return self.push(Severity::Error, &def.at, &def.name, message);
        }

        for (index, (field, member)) in fields.iter().zip(members).enumerate() {
            let label = field.name.clone().unwrap_or_else(|| index.to_string());
            let element = format!("{}.{label}", def.name);
            if member.bitfield {
                let message = format!("{} est un champ de bits C : à vérifier à la main", member.name);
                self.push(Severity::Warning, &field.at, &element, message);
                continue;
            }
            if let Some(message) = misplaced(field.name.as_deref(), index, members) {
                self.push(Severity::Error, &field.at, &element, message);
                continue;
            }
            let rust = self.resolve(&def.module, &field.ty);
            if let Err((severity, message)) = self.compare(&rust, &member.ty) {
                self.push(severity, &field.at, &element, format!("{message} (champ {})", member.name));
            }
        }
    }

    /// Structure Vulkan dont les champs portent les mêmes noms : aide à repérer un nom erroné.
    fn lookalike(&self, fields: &[Field]) -> Option<&str> {
        let names: Vec<String> = fields.iter().filter_map(|f| f.name.as_deref()).map(normalized).collect();
        let mut matches = self.registry.kinds.iter().filter_map(|(name, kind)| match kind {
            Kind::Aggregate { members, .. }
                if members.iter().map(|m| normalized(&m.name)).eq(names.iter().cloned()) =>
            {
                Some(name.as_str())
            }
            _ => None,
        });
        matches.next().filter(|_| matches.next().is_none())
    }

    // ---------------------------------------------------------- comparaison

    /// Entier ou flottant C derrière un nom : `VkBool32` donne `u32`.
    fn c_scalar(&self, name: &str) -> Option<String> {
        let scalar = match name {
            "void" => "()",
            "char" => "c_char",
            "int8_t" => "i8",
            "uint8_t" => "u8",
            "int16_t" => "i16",
            "uint16_t" => "u16",
            "int32_t" | "int" => "i32",
            "uint32_t" | "DWORD" => "u32",
            "int64_t" => "i64",
            "uint64_t" => "u64",
            "float" => "f32",
            "double" => "f64",
            "size_t" => "usize",
            _ => match self.registry.kind(name) {
                Some(Kind::Typedef(base)) => return self.c_scalar(base),
                _ => return None,
            },
        };
        Some(scalar.to_string())
    }

    fn compare(&self, rust: &RustType, c: &CType) -> Result<(), Mismatch> {
        if let RustType::Unknown(name) = rust {
            return warning(format!("type {name} introuvable dans les sources, non vérifié ; attendu : {c}"));
        }
        match c {
            CType::Array(element, len) => match rust.unwrapped() {
                RustType::Array(rust_element, rust_len) => {
                    match rust_len {
                        Some(rust_len) if *rust_len != *len as i128 => {
                            return error(format!("tableau de {rust_len} éléments au lieu de {len}"));
                        }
                        None => return warning(format!("taille du tableau non calculée ; attendu : {len}")),
                        _ => {}
                    }
                    self.compare(rust_element, element)
                }
                _ => error(format!("{rust} au lieu de {c}")),
            },
            CType::Ptr { is_const, to } => self.compare_pointer(rust, c, *is_const, to),
            CType::Base(name) => self.compare_base(rust, name),
        }
    }

    fn compare_pointer(
        &self,
        rust: &RustType,
        c: &CType,
        is_const: bool,
        to: &CType,
    ) -> Result<(), Mismatch> {
        let RustType::Ptr { is_const: rust_is_const, to: rust_to } = rust.unwrapped() else {
            return error(format!("{rust} au lieu du pointeur {c}"));
        };
        // `void*` accepte tout pointeur ; un tableau peut être passé par son adresse.
        if *to != CType::Base("void".into()) {
            let pointee = match (&**rust_to, to) {
                (RustType::Array(element, _), CType::Base(_) | CType::Ptr { .. }) => element,
                _ => rust_to,
            };
            if pointee.scalar() == Some("()") {
                return warning(format!("{rust} fait perdre le type {c}"));
            }
            self.compare(pointee, to).map_err(|(severity, message)| {
                (severity, format!("pointeur vers le mauvais type : {message}"))
            })?;
        }
        match (rust_is_const, is_const) {
            (true, false) => warning(format!("*const, alors que {c} est modifiable en C")),
            (false, true) => warning(format!("*mut, alors que {c} est constant en C")),
            _ => Ok(()),
        }
    }

    fn compare_base(&self, rust: &RustType, c_name: &str) -> Result<(), Mismatch> {
        let canonical = self.registry.canonical(c_name);
        let mismatch = || error(format!("{rust} au lieu de {c_name}"));

        if let Some(expected) = self.c_scalar(c_name) {
            return match rust.scalar() {
                Some(scalar) if scalar == expected => Ok(()),
                // c_char est signé ou non selon la plateforme.
                Some("i8" | "u8") if expected == "c_char" => Ok(()),
                Some(scalar) if scalar == rust.to_string() => mismatch(),
                Some(scalar) => error(format!("{rust} ({scalar}) au lieu de {c_name} ({expected})")),
                None => mismatch(),
            };
        }

        match self.registry.kinds.get(&canonical) {
            Some(Kind::Enum { bits }) => match rust {
                RustType::Named { vulkan: Some(vulkan), .. } if *vulkan != canonical => mismatch(),
                _ if rust.scalar().is_some_and(|scalar| is_enum_scalar(scalar, *bits)) => Ok(()),
                RustType::Named { inner: None, vulkan: Some(_), .. } => Ok(()),
                _ => mismatch(),
            },
            Some(Kind::Aggregate { .. }) => match rust {
                RustType::Named { vulkan: Some(vulkan), .. } if *vulkan == canonical => Ok(()),
                RustType::Named { vulkan: None, .. } => {
                    warning(format!("{rust} n'a pas de nom Vulkan connu ; attendu : {c_name}"))
                }
                _ => mismatch(),
            },
            Some(Kind::Handle { dispatchable }) => match (rust, rust.unwrapped()) {
                (RustType::Handle { dispatchable: rust }, _) if rust == dispatchable => Ok(()),
                (RustType::Named { vulkan: Some(vulkan), .. }, _) if *vulkan != canonical => mismatch(),
                (_, RustType::Handle { dispatchable: rust }) if rust == dispatchable => Ok(()),
                // Handle passé sous sa forme brute.
                (_, RustType::Ptr { to, .. })
                    if matches!(to.scalar(), Some("u8" | "()"))
                        || (!dispatchable && to.scalar() == Some("u64")) =>
                {
                    Ok(())
                }
                (_, inner) if !dispatchable && inner.scalar() == Some("u64") => Ok(()),
                (_, RustType::Ptr { .. }) => {
                    error(format!("{rust} est un pointeur ; {c_name} est le handle lui-même"))
                }
                _ => mismatch(),
            },
            Some(Kind::FnPointer(signature)) => match rust.unwrapped() {
                RustType::Fn(rust) => match self.compare_signature(rust, signature).into_iter().min() {
                    Some((severity, message)) => Err((severity, format!("{c_name} : {message}"))),
                    None => Ok(()),
                },
                RustType::Ptr { .. } => warning(format!("{rust} fait perdre la signature {c_name}")),
                _ => mismatch(),
            },
            // Types du système (HWND, HINSTANCE...), que le registre ne décrit pas.
            _ => match rust.unwrapped() {
                RustType::Ptr { .. } if is_windows_pointer(c_name) => Ok(()),
                inner if is_windows_pointer(c_name) && matches!(inner.scalar(), Some("isize" | "usize")) => {
                    Ok(())
                }
                _ => warning(format!("{c_name} n'est pas décrit par le registre : à vérifier à la main")),
            },
        }
    }

    fn compare_signature(&self, rust: &RustSignature, c: &Signature) -> Vec<Mismatch> {
        let mut found = Vec::new();
        if !rust.is_system {
            let message = "convention d'appel : il faut extern \"system\"";
            found.push((Severity::Error, message.to_string()));
        }

        let returns_void = c.ret == CType::Base("void".into());
        match &rust.ret {
            Some(ret) if returns_void => {
                let message = format!("retourne {ret}, mais la fonction C ne retourne rien (void)");
                found.push((Severity::Error, message));
            }
            None if !returns_void => {
                found.push((Severity::Error, format!("ne retourne rien, au lieu de {}", c.ret)));
            }
            Some(ret) => found.extend(
                self.compare(ret, &c.ret).err().map(|(s, message)| (s, format!("retour : {message}"))),
            ),
            None => {}
        }

        if rust.params.len() != c.params.len() {
            let message = format!("{} paramètres au lieu de {}", rust.params.len(), c.params.len());
            found.push((Severity::Error, message));
            return found;
        }
        for (index, ((name, ty), param)) in rust.params.iter().zip(&c.params).enumerate() {
            if let Some(message) = misplaced(name.as_deref(), index, &c.params) {
                found.push((Severity::Error, format!("paramètre {} : {message}", index + 1)));
            } else if let Err((severity, message)) = self.compare(ty, &param.ty) {
                found.push((severity, format!("paramètre {} : {message}", param.name)));
            }
        }
        found
    }

    // ------------------------------------------------------------ fonctions

    fn check_functions(&mut self) {
        let mut verified = HashSet::new();
        for load in &self.binding.loads {
            self.check_load(load, &mut verified);
        }

        // Signatures jamais reliées à un chargement : on se fie au nom du type.
        for def in &self.binding.types {
            let Shape::Alias(ty) = &def.shape else { continue };
            let RustType::Fn(signature) = self.resolve(&def.module, ty) else { continue };
            if !verified.insert(def.at.clone()) {
                continue;
            }
            let name = def.name.trim_start_matches("PFN_");
            let command = match name.get(..2) {
                Some("Vk") => format!("vk{}", &name[2..]),
                _ => name.to_string(),
            };
            let expected = match self.registry.kinds.get(&format!("PFN_{command}")) {
                Some(Kind::FnPointer(signature)) => Some(signature),
                _ => self.registry.commands.get(&command),
            };
            match expected {
                Some(expected) => {
                    self.report.functions += 1;
                    for (severity, message) in self.compare_signature(&signature, expected) {
                        self.push(severity, &def.at, &def.name, message);
                    }
                }
                // Pointeur générique, comme PFN_vkVoidFunction.
                None if signature.params.is_empty() && signature.ret.is_none() => {}
                None => {
                    let message = format!("aucune fonction Vulkan nommée {command} : signature non vérifiée");
                    self.push(Severity::Warning, &def.at, &def.name, message);
                }
            }
        }
    }

    fn check_load(&mut self, load: &Load, verified: &mut HashSet<Location>) {
        let Some(expected) = self.registry.commands.get(&load.symbol) else {
            let message = "cette fonction n'existe pas dans Vulkan".to_string();
            return self.push(Severity::Error, &load.at, &load.symbol, message);
        };
        // On signale l'écart sur la déclaration du type, là où il se corrige.
        let alias = last_segment(&load.ty)
            .and_then(|name| self.binding.find_type(&load.module, &name))
            .map(|def| (def.at.clone(), def.name.clone()));
        let RustType::Fn(signature) = self.resolve(&load.module, &load.ty) else {
            let message = "type du pointeur de fonction non reconnu : signature non vérifiée";
            return self.push(Severity::Warning, &load.at, &load.symbol, message.into());
        };
        let (at, alias_name) = alias.unwrap_or((load.at.clone(), String::new()));
        verified.insert(at.clone());
        self.report.functions += 1;

        let named_after = alias_name.strip_prefix("Vk").map(|name| format!("vk{name}"));
        let note = match named_after {
            Some(other) if other != load.symbol && self.registry.commands.contains_key(&other) => {
                format!(" ; le type {alias_name} décrit {other}, mais c'est {} qui est chargée", load.symbol)
            }
            _ => String::new(),
        };
        for (severity, message) in self.compare_signature(&signature, expected) {
            self.push(severity, &at, &load.symbol, format!("{message}{note}"));
        }
    }

    // ----------------------------------------------------------- constantes

    fn check_structure_types(&mut self) {
        for init in &self.binding.structure_types {
            let Some(vulkan) = self.vulkan_name(&init.structure) else { continue };
            let Some(Kind::Aggregate { members, .. }) = self.registry.kinds.get(&vulkan) else { continue };
            let Some(expected) = members.iter().find_map(|m| m.fixed_value.as_deref()) else { continue };
            let value = |name: &str| self.registry.constants.get(name).map(|c| c.value);
            // On compare les valeurs : un nom ...KHR et son nom définitif se valent.
            if init.constant.starts_with("VK_")
                && init.constant != expected
                && value(&init.constant) != value(expected)
            {
                let message = format!("s_type vaut {} au lieu de {expected}", init.constant);
                self.push(Severity::Error, &init.at, &init.structure, message);
            }
        }
    }

    fn check_constant(&mut self, constant: &ConstDef) {
        if constant.name == "_" {
            return;
        }
        let element = match &constant.owner {
            Some(owner) => format!("{owner}::{}", constant.name),
            None => constant.name.clone(),
        };
        if let Expr::Lit(syn::ExprLit { lit, .. }) = &constant.value
            && let Some(text) = text_literal(lit)
        {
            return self.check_extension_name(constant, &element, &text);
        }

        // Constante associée à un type étranger à Vulkan : elle appartient au moteur.
        let owner = match &constant.owner {
            Some(owner) => match self.vulkan_name(owner) {
                Some(vulkan) => Some(vulkan),
                None => return,
            },
            None => None,
        };
        let name = self.config.constantes.get(&constant.name).unwrap_or(&constant.name);
        let known = self.find_constant(name);

        let bits = self.constant_bits(constant);
        let scope = Scope { owner: constant.owner.as_deref(), locals: &[], depth: 0 };
        let value = self.eval(&constant.value, &scope).map(|value| truncate(value, bits));

        let Some((vulkan_name, expected)) = known else {
            // `RESERVED = 0` et semblables : « aucun drapeau », un nom propre au binding.
            if value == Some(0) && !name.starts_with("VK_") {
                return;
            }
            let is_enumeration =
                owner.as_ref().is_some_and(|owner| matches!(self.registry.kinds[owner], Kind::Enum { .. }));
            if is_enumeration || name.starts_with("VK_") {
                let same_value = value.and_then(|value| self.closest(name, &owner, value, bits));
                let message = match same_value {
                    Some(other) => format!("nom inconnu de Vulkan ; la même valeur s'appelle {other}"),
                    None => "nom inconnu de Vulkan, donc non vérifié".to_string(),
                };
                self.push(Severity::Warning, &constant.at, &element, message);
            }
            return;
        };

        let Some(value) = value else {
            let message = format!("valeur non calculée ; {vulkan_name} vaut {}", expected.value);
            return self.push(Severity::Warning, &constant.at, &element, message);
        };
        self.report.constants += 1;
        if value != truncate(expected.value, bits) {
            let shown = sign_extend(value, bits, expected.value);
            let message = format!("vaut {shown} ; {vulkan_name} vaut {}", expected.value);
            self.push(Severity::Error, &constant.at, &element, message);
        }
        if let (Some(owner), Some(expected_owner)) = (owner, expected.owner)
            && owner != expected_owner
            && matches!(self.registry.kinds[&owner], Kind::Enum { .. })
        {
            let message = format!("{vulkan_name} appartient à {expected_owner}, pas à {owner}");
            self.push(Severity::Error, &constant.at, &element, message);
        }
    }

    fn check_extension_name(&mut self, constant: &ConstDef, element: &str, text: &str) {
        if !text.starts_with("VK_") || text.starts_with("VK_LAYER_") {
            return;
        }
        self.report.constants += 1;
        if !self.registry.extensions.contains(text) {
            let message = format!("l'extension « {text} » n'existe pas dans Vulkan");
            self.push(Severity::Error, &constant.at, element, message);
        }
    }

    /// Accepte un préfixe `VK_` absent et une casse différente (`ASTC_4X4` pour `ASTC_4x4`), que
    /// les conventions de nommage de Rust justifient.
    fn find_constant(&self, name: &str) -> Option<(String, Constant)> {
        let constants = &self.registry.constants;
        let candidates = [name.to_string(), format!("VK_{name}")];
        let exact = candidates.iter().find_map(|name| constants.get_key_value(name));
        exact
            .or_else(|| {
                constants.iter().find(|(key, _)| candidates.iter().any(|c| c.eq_ignore_ascii_case(key)))
            })
            .map(|(name, constant)| (name.clone(), constant.clone()))
    }

    /// Constante Vulkan de même valeur, au nom le plus proche : signale une faute de frappe.
    fn closest(&self, name: &str, owner: &Option<String>, value: i128, bits: u32) -> Option<&str> {
        let owner = owner.as_ref()?;
        self.registry
            .constants
            .iter()
            .filter(|(_, c)| c.owner.as_ref() == Some(owner) && truncate(c.value, bits) == value)
            .map(|(other, _)| other.as_str())
            .min_by_key(|other| (other.len().abs_diff(name.len()), *other))
    }

    fn constant_bits(&self, constant: &ConstDef) -> u32 {
        let resolved = match (&constant.ty, &constant.owner) {
            (Some(ty), _) if last_segment(ty).as_deref() != Some("Self") => {
                self.resolve(&constant.module, ty)
            }
            (_, Some(owner)) => self.resolve_name(&constant.module, owner, 0),
            _ => return 64,
        };
        match resolved.scalar() {
            Some("u32" | "i32") => 32,
            Some("u16" | "i16") => 16,
            Some("u8" | "i8") => 8,
            _ => 64,
        }
    }

    /// Calcule les expressions constantes simples : littéraux, opérateurs, autres constantes,
    /// constructeurs `VkFormat(37)` et fonctions `const` d'une seule expression.
    fn eval(&self, expr: &Expr, scope: &Scope) -> Option<i128> {
        if scope.depth > 32 {
            return None;
        }
        let eval = |expr: &Expr| self.eval(expr, scope);
        match expr {
            Expr::Lit(literal) => match &literal.lit {
                Lit::Int(value) => value.base10_parse().ok(),
                _ => None,
            },
            Expr::Paren(inner) => eval(&inner.expr),
            Expr::Group(inner) => eval(&inner.expr),
            Expr::Cast(cast) => eval(&cast.expr),
            Expr::Field(field) => eval(&field.base),
            Expr::Unary(unary) => match unary.op {
                UnOp::Neg(_) => Some(-eval(&unary.expr)?),
                UnOp::Not(_) => Some(!eval(&unary.expr)?),
                _ => None,
            },
            Expr::Binary(binary) => {
                let (left, right) = (eval(&binary.left)?, eval(&binary.right)?);
                match binary.op {
                    BinOp::Shl(_) => left.checked_shl(right.try_into().ok()?),
                    BinOp::Shr(_) => left.checked_shr(right.try_into().ok()?),
                    BinOp::BitOr(_) => Some(left | right),
                    BinOp::BitAnd(_) => Some(left & right),
                    BinOp::BitXor(_) => Some(left ^ right),
                    BinOp::Add(_) => left.checked_add(right),
                    BinOp::Sub(_) => left.checked_sub(right),
                    BinOp::Mul(_) => left.checked_mul(right),
                    _ => None,
                }
            }
            Expr::MethodCall(call) => match (call.method.to_string().as_str(), call.args.first()) {
                ("bits" | "as_raw", None) => eval(&call.receiver),
                ("union", Some(other)) => Some(eval(&call.receiver)? | eval(other)?),
                _ => None,
            },
            Expr::Call(call) => {
                let Expr::Path(function) = &*call.func else { return None };
                let name = function.path.segments.last()?.ident.to_string();
                if let Some(const_fn) = self.binding.const_fns.get(&name) {
                    let values = call.args.iter().map(eval).collect::<Option<Vec<_>>>()?;
                    let locals: Vec<_> = const_fn.params.iter().cloned().zip(values).collect();
                    let scope = Scope { owner: None, locals: &locals, depth: scope.depth + 1 };
                    return self.eval(&const_fn.body, &scope);
                }
                match call.args.len() {
                    1 => eval(&call.args[0]),
                    _ => None,
                }
            }
            Expr::Path(path) => {
                let segments: Vec<_> = path.path.segments.iter().map(|s| s.ident.to_string()).collect();
                let name = segments.last()?;
                if let Some((_, value)) = scope.locals.iter().find(|(local, _)| local == name) {
                    return Some(*value);
                }
                let owner = match segments.iter().rev().nth(1).map(String::as_str) {
                    Some("Self") => scope.owner,
                    // Un type commence par une majuscule, un module non.
                    Some(owner) if owner.starts_with(|c: char| c.is_uppercase()) => Some(owner),
                    _ => None,
                };
                let target =
                    self.binding.constants.iter().find(|c| c.name == *name && c.owner.as_deref() == owner)?;
                let owner = target.owner.as_deref();
                self.eval(&target.value, &Scope { owner, locals: &[], depth: scope.depth + 1 })
            }
            _ => None,
        }
    }

    // ----------------------------------------------------------- exceptions

    fn apply_exceptions(&mut self) {
        let mut used = HashSet::new();
        self.report.issues.retain(|issue| {
            let exception = self.config.exceptions.iter().find(|e| e.element == issue.element);
            used.extend(exception.map(|e| e.element.as_str()));
            exception.is_none()
        });
        for exception in &self.config.exceptions {
            if !used.contains(exception.element.as_str()) {
                let message = format!("exception devenue inutile, à retirer (raison : {})", exception.raison);
                let at = Location { file: "verif-binding.toml".into(), line: 0 };
                self.push(Severity::Warning, &at, &exception.element, message);
            }
        }
    }
}

struct Scope<'s> {
    owner: Option<&'s str>,
    locals: &'s [(String, i128)],
    depth: u32,
}

/// Un champ (ou paramètre) dont le nom existe ailleurs dans la déclaration C a été déplacé.
fn misplaced(name: Option<&str>, index: usize, members: &[Member]) -> Option<String> {
    let name = normalized(name?);
    if name == normalized(&members[index].name) {
        return None;
    }
    let actual = members.iter().position(|member| normalized(&member.name) == name)?;
    Some(format!(
        "mauvais ordre : {} est en position {} en C, et {} est attendu ici",
        members[actual].name,
        actual + 1,
        members[index].name
    ))
}

/// `pipelineCacheUUID` et `pipeline_cache_uuid` donnent la même chaîne.
fn normalized(name: &str) -> String {
    name.replace('_', "").to_lowercase()
}

/// Signé ou non, un énuméré C occupe toujours la même place.
fn is_enum_scalar(scalar: &str, bits: u32) -> bool {
    match bits {
        64 => matches!(scalar, "u64" | "i64"),
        _ => matches!(scalar, "u32" | "i32"),
    }
}

fn is_rust_enum(def: &TypeDef) -> bool {
    matches!(def.shape, Shape::Integer(_)) && !def.repr.transparent
}

fn is_windows_pointer(name: &str) -> bool {
    matches!(name, "HWND" | "HINSTANCE" | "HMONITOR" | "HANDLE" | "LPCWSTR")
}

fn text_literal(lit: &Lit) -> Option<String> {
    let bytes = match lit {
        Lit::Str(text) => text.value().into_bytes(),
        Lit::CStr(text) => text.value().into_bytes(),
        Lit::ByteStr(text) => text.value(),
        _ => return None,
    };
    Some(String::from_utf8_lossy(&bytes).trim_end_matches('\0').to_string())
}

fn truncate(value: i128, bits: u32) -> i128 {
    value & ((1 << bits) - 1)
}

/// Affiche une valeur négative comme telle quand Vulkan en attend une.
fn sign_extend(value: i128, bits: u32, expected: i128) -> i128 {
    if expected < 0 && value >> (bits - 1) == 1 { value - (1 << bits) } else { value }
}

fn is_const_pointer(pointer: &syn::TypePtr) -> bool {
    matches!(pointer.mutability, syn::PointerMutability::Const(_))
}
