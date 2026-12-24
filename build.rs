use std::env;
use std::fs;
use std::path::PathBuf;

fn main() {
    println!("cargo:rerun-if-changed=assets/logo.ico");
    println!("cargo:rerun-if-changed=assets/logo_off.ico");
    println!("cargo:rerun-if-changed=src/app.manifest");

    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }

    let mut manifest_str = fs::read_to_string("src/app.manifest").expect("failed to read src/app.manifest");
    if env::var("PROFILE").as_deref() != Ok("release") {
        manifest_str = manifest_str.replace("requireAdministrator", "asInvoker");
    }
    let manifest = manifest_str.into_bytes();
    let ico_on = fs::read("assets/logo.ico").expect("failed to read assets/logo.ico");
    let ico_off = fs::read("assets/logo_off.ico").expect("failed to read assets/logo_off.ico");

    let mut icons: Vec<(u16, Vec<u8>)> = Vec::new();
    let mut next_icon_id: u16 = 1;
    let grp1 = parse_ico(&ico_on, &mut next_icon_id, &mut icons);
    let grp2 = parse_ico(&ico_off, &mut next_icon_id, &mut icons);

    // Build sorted resource tree: (type_id, Vec<(res_id, data)>)
    // Win32 resource types: RT_ICON = 3, RT_GROUP_ICON = 14, RT_MANIFEST = 24
    let mut tree: Vec<(u16, Vec<(u16, Vec<u8>)>)> = Vec::new();
    if !icons.is_empty() {
        tree.push((3, icons));
    }
    let mut groups = Vec::new();
    if !grp1.is_empty() {
        groups.push((1, grp1));
    }
    if !grp2.is_empty() {
        groups.push((2, grp2));
    }
    if !groups.is_empty() {
        tree.push((14, groups));
    }
    tree.push((24, vec![(1, manifest)]));

    let coff = build_rsrc_coff_x64(&tree);
    let out_dir = PathBuf::from(env::var("OUT_DIR").unwrap());
    let obj_path = out_dir.join("app_resources.o");
    fs::write(&obj_path, coff).expect("failed to write app_resources.o");
    println!("cargo:rustc-link-arg={}", obj_path.display());
}

fn parse_ico(ico: &[u8], next_id: &mut u16, out_icons: &mut Vec<(u16, Vec<u8>)>) -> Vec<u8> {
    if ico.len() < 6 {
        return Vec::new();
    }
    let count = u16::from_le_bytes([ico[4], ico[5]]) as usize;
    let mut entries: Vec<([u8; 12], u16)> = Vec::new();
    for i in 0..count {
        let off = 6 + i * 16;
        if off + 16 > ico.len() {
            break;
        }
        let size = u32::from_le_bytes([ico[off + 8], ico[off + 9], ico[off + 10], ico[off + 11]]) as usize;
        let data_off = u32::from_le_bytes([ico[off + 12], ico[off + 13], ico[off + 14], ico[off + 15]]) as usize;
        if data_off + size > ico.len() || size == 0 {
            continue;
        }
        let id = *next_id;
        *next_id = next_id.saturating_add(1);
        out_icons.push((id, ico[data_off..data_off + size].to_vec()));
        let mut hdr12 = [0u8; 12];
        hdr12.copy_from_slice(&ico[off..off + 12]);
        entries.push((hdr12, id));
    }
    if entries.is_empty() {
        return Vec::new();
    }
    // GRPICONDIR (6 bytes) + N * GRPICONDIRENTRY (14 bytes each)
    let mut grp = Vec::with_capacity(6 + entries.len() * 14);
    grp.extend_from_slice(&0u16.to_le_bytes()); // reserved
    grp.extend_from_slice(&1u16.to_le_bytes()); // type = icon
    grp.extend_from_slice(&(entries.len() as u16).to_le_bytes());
    for (hdr12, id) in entries {
        grp.extend_from_slice(&hdr12);
        grp.extend_from_slice(&id.to_le_bytes());
    }
    grp
}

/// Generates a minimal, spec-compliant x86_64 COFF object file containing a `.rsrc` section.
fn build_rsrc_coff_x64(tree: &[(u16, Vec<(u16, Vec<u8>)>)]) -> Vec<u8> {
    let mut rsrc: Vec<u8> = Vec::new();
    let mut relocs: Vec<(u32, u32, u16)> = Vec::new(); // (vaddr, sym_idx, type)

    let type_count = tree.len();
    let total_res: usize = tree.iter().map(|(_, items)| items.len()).sum();

    // Layout inside .rsrc:
    // 1. Root directory (Type level): 16 + 8 * type_count
    // 2. One Name/ID directory per type: sum(16 + 8 * items.len())
    // 3. One Language directory per resource: total_res * (16 + 8)
    // 4. One IMAGE_RESOURCE_DATA_ENTRY (16 bytes) per resource: total_res * 16
    // 5. Raw resource payload blobs (4-byte aligned)
    let root_size = 16 + 8 * type_count;
    let mut type_dir_offsets = Vec::with_capacity(type_count);
    let mut cur = root_size;
    for (_, items) in tree {
        type_dir_offsets.push(cur);
        cur += 16 + 8 * items.len();
    }
    let lang_dirs_start = cur;
    let data_entries_start = lang_dirs_start + total_res * 24;
    let mut data_cursor = (data_entries_start + total_res * 16 + 3) & !3;

    // Precompute payload offsets
    let mut payload_offsets = Vec::with_capacity(total_res);
    for (_, items) in tree {
        for (_, blob) in items {
            payload_offsets.push((data_cursor as u32, blob.len() as u32));
            data_cursor = (data_cursor + blob.len() + 3) & !3;
        }
    }

    // Helper: write IMAGE_RESOURCE_DIRECTORY header (16 bytes)
    let write_dir_hdr = |buf: &mut Vec<u8>, id_entries: u16| {
        buf.extend_from_slice(&0u32.to_le_bytes()); // Characteristics
        buf.extend_from_slice(&0u32.to_le_bytes()); // TimeDateStamp
        buf.extend_from_slice(&0u16.to_le_bytes()); // MajorVersion
        buf.extend_from_slice(&0u16.to_le_bytes()); // MinorVersion
        buf.extend_from_slice(&0u16.to_le_bytes()); // NumberOfNamedEntries
        buf.extend_from_slice(&id_entries.to_le_bytes());
    };

    // 1. Root directory
    write_dir_hdr(&mut rsrc, type_count as u16);
    for (ti, (type_id, _)) in tree.iter().enumerate() {
        rsrc.extend_from_slice(&(*type_id as u32).to_le_bytes());
        rsrc.extend_from_slice(&((type_dir_offsets[ti] as u32) | 0x8000_0000).to_le_bytes());
    }

    // 2. ID directories
    let mut res_idx = 0usize;
    for (_, items) in tree {
        write_dir_hdr(&mut rsrc, items.len() as u16);
        for (res_id, _) in items {
            let lang_off = (lang_dirs_start + res_idx * 24) as u32;
            rsrc.extend_from_slice(&(*res_id as u32).to_le_bytes());
            rsrc.extend_from_slice(&(lang_off | 0x8000_0000).to_le_bytes());
            res_idx += 1;
        }
    }

    // 3. Language directories (0x0409 = en-US)
    for i in 0..total_res {
        write_dir_hdr(&mut rsrc, 1);
        let entry_off = (data_entries_start + i * 16) as u32;
        rsrc.extend_from_slice(&0x0409u32.to_le_bytes());
        rsrc.extend_from_slice(&entry_off.to_le_bytes());
    }

    // 4. IMAGE_RESOURCE_DATA_ENTRY array (each needs IMAGE_REL_AMD64_ADDR32NB = 3 on its RVA field)
    for &(blob_off, blob_len) in &payload_offsets {
        let rva_field_off = rsrc.len() as u32;
        relocs.push((rva_field_off, 0, 3)); // sym 0 = .rsrc section symbol, type 3 = ADDR32NB
        rsrc.extend_from_slice(&blob_off.to_le_bytes()); // OffsetToData (relocated relative to image base)
        rsrc.extend_from_slice(&blob_len.to_le_bytes()); // Size
        rsrc.extend_from_slice(&0u32.to_le_bytes()); // CodePage
        rsrc.extend_from_slice(&0u32.to_le_bytes()); // Reserved
    }
    while rsrc.len() % 4 != 0 {
        rsrc.push(0);
    }

    // 5. Payloads
    for (_, items) in tree {
        for (_, blob) in items {
            rsrc.extend_from_slice(blob);
            while rsrc.len() % 4 != 0 {
                rsrc.push(0);
            }
        }
    }

    // Assemble COFF object:
    // Header (20) + 1 Section Header (40) = 60
    let raw_data_ptr: u32 = 60;
    let raw_data_size: u32 = rsrc.len() as u32;
    let reloc_ptr: u32 = raw_data_ptr + raw_data_size;
    let reloc_count: u16 = relocs.len() as u16;
    let sym_ptr: u32 = reloc_ptr + (relocs.len() as u32) * 10;

    let mut obj = Vec::with_capacity(sym_ptr as usize + 22);
    // IMAGE_FILE_HEADER
    obj.extend_from_slice(&0x8664u16.to_le_bytes()); // Machine = AMD64
    obj.extend_from_slice(&1u16.to_le_bytes()); // NumberOfSections
    obj.extend_from_slice(&0u32.to_le_bytes()); // TimeDateStamp
    obj.extend_from_slice(&sym_ptr.to_le_bytes()); // PointerToSymbolTable
    obj.extend_from_slice(&1u32.to_le_bytes()); // NumberOfSymbols
    obj.extend_from_slice(&0u16.to_le_bytes()); // SizeOfOptionalHeader
    obj.extend_from_slice(&0u16.to_le_bytes()); // Characteristics

    // IMAGE_SECTION_HEADER (.rsrc)
    obj.extend_from_slice(b".rsrc\0\0\0");
    obj.extend_from_slice(&0u32.to_le_bytes()); // VirtualSize
    obj.extend_from_slice(&0u32.to_le_bytes()); // VirtualAddress
    obj.extend_from_slice(&raw_data_size.to_le_bytes()); // SizeOfRawData
    obj.extend_from_slice(&raw_data_ptr.to_le_bytes()); // PointerToRawData
    obj.extend_from_slice(&reloc_ptr.to_le_bytes()); // PointerToRelocations
    obj.extend_from_slice(&0u32.to_le_bytes()); // PointerToLinenumbers
    obj.extend_from_slice(&reloc_count.to_le_bytes()); // NumberOfRelocations
    obj.extend_from_slice(&0u16.to_le_bytes()); // NumberOfLinenumbers
    // Characteristics: IMAGE_SCN_CNT_INITIALIZED_DATA (0x40) | IMAGE_SCN_MEM_READ (0x40000000)
    obj.extend_from_slice(&0x4000_0040u32.to_le_bytes());

    // Section raw bytes
    obj.extend_from_slice(&rsrc);

    // Relocations (10 bytes each)
    for (vaddr, sym, rtype) in relocs {
        obj.extend_from_slice(&vaddr.to_le_bytes());
        obj.extend_from_slice(&sym.to_le_bytes());
        obj.extend_from_slice(&rtype.to_le_bytes());
    }

    // Symbol table: 1 section symbol for ".rsrc" (18 bytes)
    obj.extend_from_slice(b".rsrc\0\0\0");
    obj.extend_from_slice(&0u32.to_le_bytes()); // Value
    obj.extend_from_slice(&1i16.to_le_bytes()); // SectionNumber (1-based)
    obj.extend_from_slice(&0u16.to_le_bytes()); // Type
    obj.push(3); // StorageClass = IMAGE_SYM_CLASS_STATIC
    obj.push(0); // NumberOfAuxSymbols

    // Empty string table (4-byte size = 4)
    obj.extend_from_slice(&4u32.to_le_bytes());

    obj
}
