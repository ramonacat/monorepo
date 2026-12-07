resource "routeros_routing_ospf_instance" "scarletwound-main" {
  provider = routeros.router-scarletwound

  name = "main"
  # TODO this should come from the ras ipam provider, once it actually exists
  router_id = "10.255.232.1"
}

resource "routeros_routing_ospf_area" "scarletwound-backbone" {
  provider = routeros.router-scarletwound

  name     = "backbone"
  instance = routeros_routing_ospf_instance.scarletwound-main.name
  area_id  = "0.0.0.0"
}

resource "routeros_routing_ospf_interface_template" "scarletwound-local-network" {
  provider = routeros.router-scarletwound

  area    = routeros_routing_ospf_area.scarletwound-backbone.name
  use_bfd = false
  cost    = 1000
  # TODO this should come from the ras ipam provider
  networks = ["10.32.0.0/14"]
  passive  = true
}

# NOTE: HACK: TODO:
# this has to be manualy ordered, as move_items won't accept a resource with a dash in its name (e.g. interface-template)
resource "routeros_routing_ospf_interface_template" "scarletwound-camera-tunnel" {
  provider = routeros.router-scarletwound
  networks = ["10.255.240.110/31"]

  area    = routeros_routing_ospf_area.scarletwound-backbone.name
  use_bfd = false
  cost    = 10000
  passive = true
}

resource "routeros_routing_ospf_interface_template" "scarletwound-tunnels" {
  provider = routeros.router-scarletwound

  area    = routeros_routing_ospf_area.scarletwound-backbone.name
  use_bfd = true
  cost    = 10000
  # TODO this should come from the ras ipam provider
  networks = ["10.255.240.0/20"]
  type     = "ptp"
}

resource "routeros_routing_ospf_interface_template" "scarletwound-kubernetes-depraysie" {
  provider = routeros.router-scarletwound

  area    = routeros_routing_ospf_area.scarletwound-backbone.name
  use_bfd = true
  cost    = 1000
  # TODO this should come from the ras ipam provider
  networks = ["10.64.0.0/11"]
}

resource "routeros_routing_bfd_configuration" "scarletwound-main" {
  provider = routeros.router-scarletwound

  disabled = false
}
