// SPDX-License-Identifier: AGPL-3.0-only
const WORDS_THAT_NAME_A_VIRTUAL_MACHINE: &[&str] =
    &["vmware", "virtualbox", "innotek", "qemu", "kvm", "xen", "parallels", "bochs", "virtual machine", "bhyve"];

pub(crate) fn names_a_virtual_machine(maker: &str, model: &str) -> bool {
    let said_by_the_firmware = format!("{maker} {model}").to_lowercase();
    WORDS_THAT_NAME_A_VIRTUAL_MACHINE.iter().any(|word| said_by_the_firmware.contains(word))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_firmware_of_a_virtual_machine_names_the_program_that_runs_it() {
        assert!(names_a_virtual_machine("VMware, Inc.", "VMware Virtual Platform"));
        assert!(names_a_virtual_machine("innotek GmbH", "VirtualBox"));
        assert!(names_a_virtual_machine("QEMU", "Standard PC (Q35 + ICH9, 2009)"));
        assert!(names_a_virtual_machine("Microsoft Corporation", "Virtual Machine"));
        assert!(names_a_virtual_machine("Parallels International GmbH.", "Parallels ARM Virtual Machine"));
    }

    #[test]
    fn the_firmware_of_a_computer_does_not() {
        assert!(!names_a_virtual_machine("Dell Inc.", "XPS 13 9310"));
        assert!(!names_a_virtual_machine("Microsoft Corporation", "Surface Laptop 5"));
        assert!(!names_a_virtual_machine("", ""));
    }
}
