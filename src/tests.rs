use crate::{filesystem::FileSystem, process_instructions, structures::*};
use log::info;
use pretty_assertions::assert_eq;
use rbx_dom_weak::types::Variant;
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, HashMap},
    fs,
    io::ErrorKind,
    time::{Instant, SystemTime, UNIX_EPOCH},
};

#[derive(Deserialize, Serialize, Debug, PartialEq)]
enum VirtualFileContents {
    Bytes(String),
    Instance(HashMap<String, Variant>),
    Vfs(VirtualFileSystem),
}

#[derive(Deserialize, Serialize, Debug, PartialEq)]
struct VirtualFile {
    contents: VirtualFileContents,
}

#[derive(Deserialize, Serialize, Debug, Default)]
struct VirtualFileSystem {
    files: BTreeMap<String, VirtualFile>,
    tree: BTreeMap<String, TreePartition>,
    #[serde(skip)]
    finished: bool,
}

impl PartialEq<VirtualFileSystem> for VirtualFileSystem {
    fn eq(&self, rhs: &VirtualFileSystem) -> bool {
        // Compare with line ending normalization
        self.files_eq(&rhs.files) && self.tree == rhs.tree
    }
}

impl VirtualFileSystem {
    fn files_eq(&self, other: &BTreeMap<String, VirtualFile>) -> bool {
        if self.files.len() != other.len() {
            return false;
        }

        for (key, value) in &self.files {
            match other.get(key) {
                Some(other_value) => {
                    if !value.eq_normalized(other_value) {
                        return false;
                    }
                }
                None => return false,
            }
        }
        true
    }
}

impl VirtualFile {
    fn eq_normalized(&self, other: &VirtualFile) -> bool {
        match (&self.contents, &other.contents) {
            (VirtualFileContents::Bytes(a), VirtualFileContents::Bytes(b)) => {
                a.replace("\r\n", "\n") == b.replace("\r\n", "\n")
            }
            (VirtualFileContents::Vfs(a), VirtualFileContents::Vfs(b)) => {
                a.files_eq(&b.files) && a.tree == b.tree
            }
            _ => self.contents == other.contents,
        }
    }
}

impl InstructionReader for VirtualFileSystem {
    fn finish_instructions(&mut self) {
        self.finished = true;
    }

    fn read_instruction<'a>(&mut self, instruction: Instruction<'a>) {
        match instruction {
            Instruction::AddToTree { name, partition } => {
                self.tree.insert(name, partition);
            }

            Instruction::CreateFile { filename, contents } => {
                let parent = filename
                    .parent()
                    .expect("no parent?")
                    .to_string_lossy()
                    .replace("\\", "/");
                let filename = filename
                    .file_name()
                    .expect("no filename?")
                    .to_string_lossy()
                    .replace("\\", "/");

                let system = if parent == "" {
                    self
                } else {
                    match self
                        .files
                        .get_mut(&parent)
                        .unwrap_or_else(|| panic!("no folder for {:?}", parent))
                        .contents
                    {
                        VirtualFileContents::Vfs(ref mut system) => system,
                        _ => unreachable!("attempt to parent to a file"),
                    }
                };

                let contents_string = String::from_utf8_lossy(&contents).into_owned();
                let rbxmx = filename.ends_with(".rbxmx");
                system.files.insert(
                    filename,
                    VirtualFile {
                        contents: if rbxmx {
                            let tree = rbx_xml::from_str_default(&contents_string)
                                .expect("couldn't decode encoded xml");
                            let child_id = tree.root().children()[0];
                            let child_instance = tree.get_by_ref(child_id).unwrap();
                            VirtualFileContents::Instance(
                                child_instance
                                    .properties
                                    .iter()
                                    .map(|(k, v)| (k.to_string(), v.clone()))
                                    .collect(),
                            )
                        } else {
                            VirtualFileContents::Bytes(contents_string)
                        },
                    },
                );
            }

            Instruction::CreateFolder { folder } => {
                let name = folder.to_string_lossy().replace("\\", "/");
                self.files.insert(
                    name,
                    VirtualFile {
                        contents: VirtualFileContents::Vfs(VirtualFileSystem::default()),
                    },
                );
            }
        }
    }
}

#[test]
fn run_tests() {
    let _ = env_logger::init();
    for entry in fs::read_dir("./test-files").expect("couldn't read test-files") {
        let entry = entry.unwrap();
        let path = entry.path();
        info!("testing {:?}", path);

        let mut source_path = path.clone();
        source_path.push("source.rbxmx");
        let source = fs::read_to_string(&source_path).expect("couldn't read source.rbxmx");

        let time = Instant::now();
        let tree = rbx_xml::from_str_default(&source).expect("couldn't deserialize source.rbxmx");
        info!(
            "decoding for {:?} took {}ms",
            path,
            Instant::now().duration_since(time).as_millis()
        );

        let mut vfs = VirtualFileSystem::default();
        let time = Instant::now();
        process_instructions(&tree, &mut vfs);
        info!(
            "processing instructions for {:?} took {}ms",
            path,
            Instant::now().duration_since(time).as_millis()
        );

        let mut expected_path = path.clone();
        expected_path.push("output.json");
        assert!(vfs.finished, "finish_instructions was not called");

        if let Ok(expected) = fs::read_to_string(&expected_path) {
            assert_eq!(
                serde_json::from_str::<VirtualFileSystem>(&expected).unwrap(),
                vfs,
            );
        } else {
            let output = serde_json::to_string_pretty(&vfs).unwrap();
            fs::write(&expected_path, output).expect("couldn't write to output.json");
        }

        let filesystem_path = path.join("filesystem");
        if let Err(error) = fs::remove_dir_all(&filesystem_path) {
            match error.kind() {
                ErrorKind::NotFound => {}
                other => panic!("couldn't remove filesystem dir: {:?}", other),
            }
        }

        fs::create_dir(&filesystem_path).unwrap();

        let mut filesystem = FileSystem::from_root(filesystem_path);
        process_instructions(&tree, &mut filesystem);
    }
}

#[test]
fn sanitizes_problematic_windows_path_components() {
    assert_eq!(crate::path_utils::sanitize_path_component("Who?"), "Who_");
    assert_eq!(crate::path_utils::sanitize_path_component("CON"), "_CON");
    assert_eq!(
        crate::path_utils::sanitize_path_component("Folder/Slash"),
        "Folder_Slash"
    );
    assert_eq!(crate::path_utils::sanitize_path_component(".."), "__");
}

#[test]
fn writes_sanitized_paths_to_filesystem() {
    let source = r#"<roblox xmlns:xmime="http://www.w3.org/2005/05/xmlmime" xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance" xsi:noNamespaceSchemaLocation="http://www.roblox.com/roblox.xsd" version="4">
	<Meta name="ExplicitAutoJoints">true</Meta>
	<External>null</External>
	<External>nil</External>
	<Item class="ReplicatedStorage" referent="RBX1">
		<Properties>
			<string name="Name">ReplicatedStorage</string>
			<BinaryString name="Tags"></BinaryString>
		</Properties>
		<Item class="Folder" referent="RBX2">
			<Properties>
				<string name="Name">Who?</string>
				<BinaryString name="Tags"></BinaryString>
			</Properties>
			<Item class="ModuleScript" referent="RBX3">
				<Properties>
					<Content name="LinkedSource"><null></null></Content>
					<string name="Name">CON</string>
					<string name="ScriptGuid">{00000000-0000-0000-0000-000000000000}</string>
					<ProtectedString name="Source"><![CDATA[return true
]]></ProtectedString>
					<BinaryString name="Tags"></BinaryString>
				</Properties>
			</Item>
		</Item>
		<Item class="Folder" referent="RBX4">
			<Properties>
				<string name="Name">Who*</string>
				<BinaryString name="Tags"></BinaryString>
			</Properties>
			<Item class="ModuleScript" referent="RBX5">
				<Properties>
					<Content name="LinkedSource"><null></null></Content>
					<string name="Name">CON</string>
					<string name="ScriptGuid">{00000000-0000-0000-0000-000000000001}</string>
					<ProtectedString name="Source"><![CDATA[return false
]]></ProtectedString>
					<BinaryString name="Tags"></BinaryString>
				</Properties>
			</Item>
		</Item>
	</Item>
</roblox>"#;

    let tree = rbx_xml::from_str_default(source).expect("couldn't deserialize inline source");
    let root = std::env::temp_dir().join(format!(
        "rbxlx-to-rojo-invalid-name-test-{}-{}",
        std::process::id(),
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("time went backwards")
            .as_nanos()
    ));

    fs::create_dir(&root).expect("couldn't create temp filesystem root");

    let mut filesystem = FileSystem::from_root(root.clone());
    process_instructions(&tree, &mut filesystem);

    assert!(root.join("src/ReplicatedStorage/Who_/_CON.luau").exists());
    assert!(root.join("src/ReplicatedStorage/Who_~1/_CON.luau").exists());

    let project: serde_json::Value = serde_json::from_str(
        &fs::read_to_string(root.join("default.project.json"))
            .expect("couldn't read default.project.json"),
    )
    .expect("couldn't decode default.project.json");

    assert_eq!(
        project["tree"]["ReplicatedStorage"]["$path"],
        serde_json::Value::String("src/ReplicatedStorage".to_string())
    );

    fs::remove_dir_all(&root).expect("couldn't clean up temp filesystem root");
}

#[test]
fn xml_cleanup_recovers_from_invalid_preamble_before_roblox_root() {
    let raw = r#"<!-- exported by something -- invalid xml comment -->
<?xml version="1.0" encoding="utf-8"?>
<roblox xmlns:xmime="http://www.w3.org/2005/05/xmlmime" xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance" xsi:noNamespaceSchemaLocation="http://www.roblox.com/roblox.xsd" version="4">
	<Meta name="ExplicitAutoJoints">true</Meta>
	<External>null</External>
	<External>nil</External>
</roblox>
garbage after root"#;

    assert!(rbx_xml::from_str_default(raw).is_err());

    let cleaned = crate::xml_clean::prepare_xml_for_decode(raw, &[]);
    let tree = rbx_xml::from_str_default(&cleaned).expect("cleaned xml should deserialize");

    assert_eq!(tree.root().children().len(), 0);
}
