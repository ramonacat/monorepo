module "scarletwound-vlan10" {
  source = "../routeros-vlan"
  providers = {
    routeros = routeros.router-scarletwound
  }

  name = "cameras"
  cidr = "10.32.9.0/24"

  vlan_id   = 10
  interface = routeros_interface_bridge.scarletwound-bridge0.name
  tagged_ports = [
    routeros_interface_bridge.scarletwound-bridge0.name,
  ]
  untagged_ports = [
    routeros_interface_wireless.scarletwound-wlan1-cameras.name,
    routeros_interface_wireless.scarletwound-wlan2-cameras.name,
  ]
}

resource "routeros_interface_list_member" "scarletwound-lan-vlan10" {
  provider  = routeros.router-scarletwound
  interface = module.scarletwound-vlan10.vlan_interface
  list      = routeros_interface_list.scarletwound-lan.name
}

resource "routeros_interface_list_member" "scarletwound-internet-access-vlan10" {
  provider  = routeros.router-scarletwound
  interface = module.scarletwound-vlan10.vlan_interface
  list      = routeros_interface_list.scarletwound-internet-access.name

  disabled = true
}

resource "routeros_ip_dhcp_server_lease" "scarletwound-vlan10-camera-bedroom1" {
  provider = routeros.router-scarletwound

  mac_address = "00:5F:67:B4:EC:08"
  address     = "10.32.9.253"
}
