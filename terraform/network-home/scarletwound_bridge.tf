resource "routeros_interface_bridge" "scarletwound-bridge0" {
  provider = routeros.router-scarletwound

  name              = "bridge0"
  igmp_snooping     = true
  multicast_querier = true
}

resource "routeros_interface_bridge_port" "scarletwound-ether1" {
  provider    = routeros.router-scarletwound
  interface   = routeros_interface_ethernet.scarletwound-ether[0].name
  bridge      = routeros_interface_bridge.scarletwound-bridge0.name
  frame_types = "admit-only-untagged-and-priority-tagged"
  pvid        = 2
}

resource "routeros_interface_bridge_port" "scarletwound-ether2" {
  provider    = routeros.router-scarletwound
  interface   = routeros_interface_ethernet.scarletwound-ether[1].name
  bridge      = routeros_interface_bridge.scarletwound-bridge0.name
  frame_types = "admit-only-untagged-and-priority-tagged"
  pvid        = 4
}

resource "routeros_interface_bridge_port" "scarletwound-ether3" {
  provider    = routeros.router-scarletwound
  interface   = routeros_interface_ethernet.scarletwound-ether[2].name
  bridge      = routeros_interface_bridge.scarletwound-bridge0.name
  frame_types = "admit-only-vlan-tagged"
  pvid        = 3
}

resource "routeros_interface_bridge_port" "scarletwound-ether4" {
  provider    = routeros.router-scarletwound
  interface   = routeros_interface_ethernet.scarletwound-ether[3].name
  bridge      = routeros_interface_bridge.scarletwound-bridge0.name
  frame_types = "admit-only-vlan-tagged"
  pvid        = 3
}

resource "routeros_interface_bridge_port" "scarletwound-ether5" {
  provider    = routeros.router-scarletwound
  interface   = routeros_interface_ethernet.scarletwound-ether[4].name
  bridge      = routeros_interface_bridge.scarletwound-bridge0.name
  frame_types = "admit-all"
  pvid        = 2
}

resource "routeros_bridge_port" "scarletwound-wlan1-iot" {
  provider    = routeros.router-scarletwound
  interface   = routeros_interface_wireless.scarletwound-wlan1-iot.name
  bridge      = routeros_interface_bridge.scarletwound-bridge0.name
  frame_types = "admit-only-untagged-and-priority-tagged"
  pvid        = module.scarletwound-vlan6.vlan_id
}

resource "routeros_bridge_port" "scarletwound-wlan2-iot" {
  provider    = routeros.router-scarletwound
  interface   = routeros_interface_wireless.scarletwound-wlan2-iot.name
  bridge      = routeros_interface_bridge.scarletwound-bridge0.name
  frame_types = "admit-only-untagged-and-priority-tagged"
  pvid        = module.scarletwound-vlan6.vlan_id
}

resource "routeros_bridge_port" "scarletwound-wlan1-low-privilege" {
  provider    = routeros.router-scarletwound
  interface   = routeros_interface_wireless.scarletwound-wlan1-low-privilege.name
  bridge      = routeros_interface_bridge.scarletwound-bridge0.name
  frame_types = "admit-only-untagged-and-priority-tagged"
  pvid        = module.scarletwound-vlan5.vlan_id
}

resource "routeros_bridge_port" "scarletwound-wlan2-low-privilege" {
  provider    = routeros.router-scarletwound
  interface   = routeros_interface_wireless.scarletwound-wlan2-low-privilege.name
  bridge      = routeros_interface_bridge.scarletwound-bridge0.name
  frame_types = "admit-only-untagged-and-priority-tagged"
  pvid        = module.scarletwound-vlan5.vlan_id
}

resource "routeros_interface_list_member" "scarletwound-lan-bridge0" {
  provider  = routeros.router-scarletwound
  interface = routeros_interface_bridge.scarletwound-bridge0.name
  list      = routeros_interface_list.scarletwound-lan.name
}

resource "routeros_bridge_port" "scarletwound-wlan1-cameras" {
  provider    = routeros.router-scarletwound
  interface   = routeros_interface_wireless.scarletwound-wlan1-cameras.name
  bridge      = routeros_interface_bridge.scarletwound-bridge0.name
  frame_types = "admit-only-untagged-and-priority-tagged"
  pvid        = module.scarletwound-vlan10.vlan_id
}

resource "routeros_bridge_port" "scarletwound-wlan2-cameras" {
  provider    = routeros.router-scarletwound
  interface   = routeros_interface_wireless.scarletwound-wlan2-cameras.name
  bridge      = routeros_interface_bridge.scarletwound-bridge0.name
  frame_types = "admit-only-untagged-and-priority-tagged"
  pvid        = module.scarletwound-vlan10.vlan_id
}
