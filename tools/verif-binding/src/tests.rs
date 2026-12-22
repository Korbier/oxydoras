//! Chaque test introduit une erreur dans un petit binding correct et vérifie qu'elle est vue.
//! Un vérificateur qui ne voit plus rien serait vert en permanence : c'est ce qu'on évite ici.

use crate::binding::Binding;
use crate::check::{Config, Report, Severity, check};
use crate::registry::Registry;

const REGISTRY: &str = r#"<registry>
  <types>
    <type category="basetype">typedef <type>uint32_t</type> <name>VkBool32</name>;</type>
    <type category="basetype">typedef <type>uint32_t</type> <name>VkFlags</name>;</type>
    <type category="bitmask" requires="VkImageUsageFlagBits">typedef <type>VkFlags</type> <name>VkImageUsageFlags</name>;</type>
    <type category="bitmask">typedef <type>VkFlags</type> <name>VkImageCreateFlags</name>;</type>
    <type category="handle"><type>VK_DEFINE_HANDLE</type>(<name>VkDevice</name>)</type>
    <type category="handle"><type>VK_DEFINE_NON_DISPATCHABLE_HANDLE</type>(<name>VkImage</name>)</type>
    <type category="enum" name="VkStructureType"/>
    <type category="struct" name="VkOffset2D">
      <member><type>int32_t</type> <name>x</name></member>
      <member><type>int32_t</type> <name>y</name></member>
    </type>
    <type category="struct" name="VkImageCreateInfo">
      <member values="VK_STRUCTURE_TYPE_IMAGE_CREATE_INFO"><type>VkStructureType</type> <name>sType</name></member>
      <member>const <type>void</type>* <name>pNext</name></member>
      <member><type>VkImageUsageFlags</type> <name>usage</name></member>
      <member><type>uint32_t</type> <name>mipLevels</name></member>
      <member><type>uint32_t</type> <name>arrayLayers</name></member>
      <member><type>char</type> <name>label</name>[<enum>VK_MAX_LABEL</enum>]<comment>texte</comment></member>
      <member>const <type>char</type>* const* <name>ppNames</name></member>
      <member api="vulkansc"><type>uint32_t</type> <name>scOnly</name></member>
    </type>
  </types>
  <enums name="API Constants"><enum type="uint32_t" value="256" name="VK_MAX_LABEL"/><enum type="uint32_t" value="(~0U)" name="VK_IGNORED"/></enums>
  <enums name="VkStructureType" type="enum">
    <enum value="0" name="VK_STRUCTURE_TYPE_APPLICATION_INFO"/>
    <enum value="14" name="VK_STRUCTURE_TYPE_IMAGE_CREATE_INFO"/>
  </enums>
  <enums name="VkImageUsageFlagBits" type="bitmask"><enum bitpos="2" name="VK_IMAGE_USAGE_SAMPLED_BIT"/></enums>
  <commands>
    <command><proto><type>void</type> <name>vkDestroyImage</name></proto>
      <param><type>VkDevice</type> <name>device</name></param>
      <param><type>VkImage</type> <name>image</name></param></command>
    <command><proto><type>void</type> <name>vkUseImage</name></proto>
      <param><type>VkDevice</type> <name>device</name></param>
      <param>const <type>VkImageCreateInfo</type>* <name>pCreateInfo</name></param></command>
  </commands>
  <extensions>
    <extension name="VK_KHR_swapchain" number="2" supported="vulkan"><require>
      <enum offset="0" extends="VkStructureType" name="VK_STRUCTURE_TYPE_SWAPCHAIN_CREATE_INFO_KHR"/>
      <enum offset="4" dir="-" extends="VkStructureType" name="VK_STRUCTURE_TYPE_NEGATIVE_KHR"/>
    </require></extension>
  </extensions>
</registry>"#;

const BINDING: &str = r#"
#[repr(transparent)] pub struct VkHandle(pub *mut u8);
#[repr(transparent)] pub struct VkNonDispatchableHandle(pub *mut u64);
#[repr(C)] pub struct VkOffset2D(i32, i32);
pub const VK_MAX_LABEL: usize = 256;
pub const VK_IGNORED: u32 = !0;
pub const SWAPCHAIN: &CStr = c"VK_KHR_swapchain";
bitflags! {
    #[repr(transparent)]
    pub struct VkImageUsageFlags: u32 { const VK_IMAGE_USAGE_SAMPLED_BIT = 1 << 2; }
}
#[repr(transparent)] pub struct VkStructureType(pub i32);
impl VkStructureType {
    pub const VK_STRUCTURE_TYPE_APPLICATION_INFO: Self = Self(0);
    pub const VK_STRUCTURE_TYPE_IMAGE_CREATE_INFO: Self = Self(14);
    pub const VK_STRUCTURE_TYPE_SWAPCHAIN_CREATE_INFO_KHR: Self = Self(1000001000);
    pub const VK_STRUCTURE_TYPE_NEGATIVE_KHR: Self = Self(-1000001004);
}
#[repr(C)]
pub struct VkImageCreateInfo<'a> {
    pub s_type: VkStructureType,
    pub p_next: *const c_void,
    pub usage: VkImageUsageFlags,
    pub mip_levels: u32,
    pub array_layers: u32,
    pub label: [c_char; VK_MAX_LABEL],
    pub pp_names: *const *const c_char,
    marker: PhantomData<&'a ()>,
}
impl Default for VkImageCreateInfo<'_> {
    fn default() -> Self {
        Self { s_type: VkStructureType::VK_STRUCTURE_TYPE_IMAGE_CREATE_INFO, ..todo!() }
    }
}
type VkDestroyImage = unsafe extern "system" fn(device: *const u8, image: VkNonDispatchableHandle);
type VkUseImage = unsafe extern "system" fn(device: *const u8, p_create_info: *const VkImageCreateInfo);
struct Table { destroy_image: VkDestroyImage }
impl Table {
    fn new(library: &Library) -> Self { Table { destroy_image: *library.get(b"vkDestroyImage\0") } }
}
"#;

fn run(source: &str) -> Report {
    let config = r#"[types]
VkHandle = "@dispatchable"
VkNonDispatchableHandle = "@non-dispatchable""#;
    let config: Config = toml::from_str(config).unwrap();
    let mut binding = Binding::default();
    binding.add_source(source, "binding.rs", vec!["binding".into()]).unwrap();
    binding.resolve_field_loads();
    check(&Registry::parse(REGISTRY).unwrap(), &binding, &config)
}

/// Remplace `from` par `to` dans le binding correct et attend une seule erreur, sur `element`.
#[track_caller]
fn expect_error(from: &str, to: &str, element: &str, message: &str) {
    assert!(BINDING.contains(from), "texte absent du binding de test : {from}");
    let report = run(&BINDING.replacen(from, to, 1));
    let errors: Vec<_> = report.issues.iter().filter(|i| i.severity == Severity::Error).collect();
    assert_eq!(errors.len(), 1, "{:#?}", report.issues);
    assert_eq!(errors[0].element, element);
    assert!(errors[0].message.contains(message), "{}", errors[0].message);
}

#[test]
fn accepts_a_correct_binding() {
    let report = run(BINDING);
    assert_eq!(report.issues, []);
    assert_eq!((report.structures, report.constants, report.functions), (2, 8, 2));
}

#[test]
fn detects_a_wrong_sign() {
    expect_error("VkOffset2D(i32, i32)", "VkOffset2D(i32, u32)", "VkOffset2D.1", "int32_t");
}

#[test]
fn detects_a_wrong_width() {
    expect_error("mip_levels: u32", "mip_levels: u64", "VkImageCreateInfo.mip_levels", "u64");
}

#[test]
fn detects_a_missing_field() {
    expect_error("pub array_layers: u32,", "", "VkImageCreateInfo", "6 champs au lieu de 7");
}

#[test]
fn detects_swapped_fields_of_the_same_type() {
    let from = "pub mip_levels: u32,\n    pub array_layers: u32,";
    let to = "pub array_layers: u32,\n    pub mip_levels: u32,";
    let report = run(&BINDING.replace(from, to));
    assert_eq!(report.issues.len(), 2);
    assert!(report.issues.iter().all(|issue| issue.message.contains("mauvais ordre")));
}

#[test]
fn detects_a_wrong_array_length() {
    expect_error("[c_char; VK_MAX_LABEL]", "[c_char; 128]", "VkImageCreateInfo.label", "128");
}

#[test]
fn detects_a_missing_repr() {
    expect_error("#[repr(C)]\npub struct VkImage", "pub struct VkImage", "VkImageCreateInfo", "repr(C)");
}

#[test]
fn detects_wrong_constants() {
    expect_error("1 << 2", "1 << 3", "VkImageUsageFlags::VK_IMAGE_USAGE_SAMPLED_BIT", "vaut 8");
    expect_error(
        "1000001000",
        "1000002000",
        "VkStructureType::VK_STRUCTURE_TYPE_SWAPCHAIN_CREATE_INFO_KHR",
        "vaut",
    );
    expect_error("u32 = !0", "u32 = 0", "VK_IGNORED", "vaut 0");
    expect_error("VK_KHR_swapchain", "VK_KHR_swapchian", "SWAPCHAIN", "n'existe pas");
}

#[test]
fn detects_a_wrong_structure_type() {
    let from = "VkStructureType::VK_STRUCTURE_TYPE_IMAGE_CREATE_INFO,";
    let to = "VkStructureType::VK_STRUCTURE_TYPE_APPLICATION_INFO,";
    expect_error(from, to, "VkImageCreateInfo", "s_type");
}

#[test]
fn detects_wrong_signatures() {
    let end = "image: VkNonDispatchableHandle);";
    expect_error(end, "image: VkNonDispatchableHandle) -> u32;", "vkDestroyImage", "ne retourne rien");
    expect_error(end, "image: *const VkNonDispatchableHandle);", "vkDestroyImage", "handle lui-même");
    expect_error(end, "image: VkNonDispatchableHandle, extra: u32);", "vkDestroyImage", "3 paramètres");
    expect_error("*const VkImageCreateInfo", "*const VkOffset2D", "VkUseImage", "mauvais type");
}

#[test]
fn checks_a_function_stored_in_a_wrapper() {
    let wrapped = BINDING.replacen("destroy_image: VkDestroyImage }", "destroy_image: VkDeviceFn<VkDestroyImage> }", 1);
    assert_ne!(wrapped, BINDING);
    let wrong = wrapped.replacen("image: VkNonDispatchableHandle)", "image: u32)", 1);
    assert_ne!(wrong, wrapped);
    assert!(run(&wrapped).issues.is_empty(), "{:#?}", run(&wrapped).issues);
    assert_eq!(run(&wrong).issues.iter().filter(|i| i.severity == Severity::Error).count(), 1);
}

#[test]
fn detects_a_function_loaded_under_another_name() {
    expect_error("b\"vkDestroyImage", "b\"vkUseImage", "vkUseImage", "mais c'est vkUseImage");
    expect_error("b\"vkDestroyImage", "b\"vkDestroyImagee", "vkDestroyImagee", "n'existe pas");
}

#[test]
fn follows_imports_when_two_modules_share_a_name() {
    let mut binding = Binding::default();
    let add = |binding: &mut Binding, source: &str, module: &str| {
        binding.add_source(source, module, vec![module.into()]).unwrap();
    };
    add(&mut binding, "#[repr(C)] pub struct VkOffset2D(i32, i32);", "good");
    add(&mut binding, "#[repr(C)] pub struct VkOffset2D(i32);", "bad");
    add(&mut binding, "use crate::good::VkOffset2D;", "user");
    let found = binding.find_type(&["user".into()], "VkOffset2D").unwrap();
    assert_eq!(found.at.file, "good");
}
