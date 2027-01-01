# Home setup guide

Control what each device on your Wi-Fi can reach, and when. This guide uses a
Raspberry Pi and Docker. You don't need to build anything.

**You need:** a Raspberry Pi 3 or newer with a **64-bit** OS, always switched on
and preferably wired to your router, and the password for your router's settings page.
A small Linux PC works the same way.

In the examples the Pi's address is `192.168.1.10`. Use your own.

## 1. Give the Pi a fixed address

In your router's settings, find **DHCP reservation** (or "address reservation")
and reserve an address for the Pi. If the address changed later, every device
at home would lose internet.

## 2. Install

On the Pi, check that it is 64-bit. This should print `aarch64`:

```bash
uname -m
```

Install Docker by following [Docker's guide for Debian](https://docs.docker.com/engine/install/debian/),
which also covers 64-bit Raspberry Pi OS. Then:

```bash
mkdir -p ~/ferrite && cd ~/ferrite
curl -fsSLO https://raw.githubusercontent.com/sks/ferrite-server/main/docker-compose.yml
sudo docker compose up -d
```

Open `http://192.168.1.10` and **set a password first**, under Settings →
Access control. Until you do, anyone on your Wi-Fi can change the rules.

Use Docker on Linux, such as on the Pi. Docker on a Mac or Windows PC hides
which device is asking, so per-device rules don't work there.

## 3. Test with one device

Before changing the whole house, set the DNS server to `192.168.1.10` by hand in
one phone's Wi-Fi settings, and remove any other DNS server listed. Browse a few
sites. The phone should appear under **Clients** and its lookups under **Query log**.

## 4. Switch the whole house over

In your router's settings, look for **DHCP** or **LAN** settings (not WAN or
Internet):

1. Set the primary DNS server to `192.168.1.10`.
2. Leave the secondary DNS empty, or enter `192.168.1.10` again. With any other
   address there, devices will use it at random and skip your rules.
3. If your network uses IPv6, turn off the router's IPv6 DNS announcement, or
   point it at the Pi too. Otherwise devices can skip your rules over IPv6.
4. Save, then turn Wi-Fi off and on again on each device.

**Router won't let you change DNS?** This is common with internet providers'
routers. Ferrite can hand out addresses itself: turn off DHCP on the router,
then turn it on in Ferrite's **DHCP** page. Only one of them may run at a time.

**To undo everything,** set the router's DNS back to automatic.

If the Pi is off, devices lose internet names until it is back or you undo this.

## 5. Set rules

Name your devices on the **Clients** page, then open **Profiles → Add profile**:

| Choice | What it does |
| --- | --- |
| Kids | Blocks social media, filters search, limits YouTube. Always on. |
| Bedtime | Blocks the internet from 21:30 to 07:00. |
| Homework | Blocks video, social media and games on weekdays, 16:00 to 18:00. |
| Smart device | Allows only the addresses a camera, TV or plug needs. |

Pick the devices, change the times if you like, and save.

Only one profile applies to a device at a time: the first in the list that is on
now. Bedtime and Homework are added above the others so that they win during
their hours. The arrows change the order.

### Protect a smart device

1. Let the device run normally for about three days. Use all its features.
2. Add a **Smart device** profile and pick the device. Use one profile per device.
3. Press **Check its history** and untick anything that doesn't look like it
   belongs to the maker.
4. Press **Allow these, block everything else**, then save.

If something stops working later, such as an update, open the profile again and
use **Something stopped working?** to see and allow what was blocked.

## 6. Look up history

**Query log** shows which device looked up which domain, and when. Filter it by
device, domain or time. History is kept for 30 days; change that under Settings →
Log retention. It is stored in a SQLite database on the Pi.

It records site names, not pages or messages. Tell the people in your home that
it is on.

## What this can't do

This works on DNS: looking up a site's address. It is one layer, not a complete
security system.

- **VPNs, mobile data and encrypted DNS** go around it. In Settings you can turn
  off iCloud Private Relay for your network. On Android, set Private DNS to off.
- **Connections already open** may continue for a while after a block starts.
- **A device that connects straight to an IP address** is not stopped.
- **Devices at home can still reach each other.** Put smart devices on your
  router's guest network as well, if it has one.
- **Phones with a changing Wi-Fi address** look like new devices and lose their
  rules. Set the phone's private Wi-Fi address to *Fixed* or off for your network.

To close more gaps, block outgoing ports 53 and 853 in your router's firewall for
every device except the Pi.
