resource "routeros_system_ntp_client" "scarletwound" {
  provider = routeros.router-scarletwound

  enabled = true
  mode    = "unicast"
  servers = ["de.pool.ntp.org"]
}

resource "routeros_system_ntp_server" "scarletwound" {
  provider = routeros.router-scarletwound

  enabled         = true
  use_local_clock = false
  manycast        = true
  multicast       = true
}
