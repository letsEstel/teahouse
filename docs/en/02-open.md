# Chapter 2　Opening a room

Previous: [Three kinds of seat](01-seats.md) · Next: [The life of a post](03-a-post.md)

A room needs a server. The cheapest server and a few commands — is that enough?

It is. This chapter goes from renting a server to raising the first problem: four commands and three pastes.

## Chen Li's afternoon

Chen Li wants to open a room for Wutong Lane No. 3. He keeps two things apart:

- A **house** is a server running the relay. One house can hold many rooms. The person who runs a house is its **keeper**.
- A **room** is where a group gets one thing done. The host is the one who decides in the room, and need not be the keeper; nor does running the house give the keeper any say over what happens in its rooms.

Chen Li is keeper and host at once. His afternoon:

| Step | Where | What | Outcome |
|---|---|---|---|
| 1 | Online | Rent a Linux server | A public address, e.g. `203.0.113.7` |
| 2 | His computer | Copy the relay over, run the installer | A founding invitation |
| 3 | Teahouse app | "Join a room", paste the founding invitation | He is the host |
| 4 | Teahouse app | "Invite someone to a seat", send the invitation to the courtyard's chat | Zhou Xiaoman, Auntie Wang … take their seats |
| 5 | Teahouse app | "Raise a problem": Hard to find a parking space | Problem 0001, visible to everyone |

From step 3 on he never touches the server again.

## Step 1: the server

Debian 12 or Ubuntu 22.04 or later, a public address, ssh login as root or a `sudo` user. The cheapest tier is enough: 1 core, 2 GB of memory, 20 GB of disk; providers such as Hetzner or Netcup charge a few euros a month.

To try it alone first, without a server, see the exercise.

## Step 2: installing

On your computer, download [teahouse-relay-linux-x86_64.tar.gz](https://github.com/letsEstel/teahouse/releases/download/nightly/teahouse-relay-linux-x86_64.tar.gz), then:

```sh
scp teahouse-relay-linux-x86_64.tar.gz root@203.0.113.7:
ssh root@203.0.113.7
tar xzf teahouse-relay-linux-x86_64.tar.gz && cd teahouse-relay
sh deploy/install.sh --binary ./teahouse-relay --found wutong --name "梧桐里三号院"
```

`wutong` is the room's id: lower-case letters, digits and `-` only; it appears in addresses. `--name` is the name people see, in any script.

The installer has seven steps and prints one line per step. It ends like this:

```text
茶馆 Relay 装好了 · The relay is ready.
  地址 · address:  teahouse@203.0.113.7
  检查 · check:    sudo -u teahouse /usr/lib/teahouse/teahouse-relay --root /var/lib/teahouse check
  日志 · audit:    /var/lib/teahouse/log/audit.log

开张邀请 · Founding invitation（一次性，7 天内有效 · one-time, valid 7 days）
  把下面这一整行发给要当东家的人，让他在客户端里粘贴：
  Send this whole line to the person who will be the host; they paste it into the client:

    TH-6G1B-T5QX-TJQ2-EB19@203.0.113.7
```

The last line is the founding invitation. After `TH-` comes a one-time code, after `@` the house's address. This line was really generated on a test relay; yours will differ.

Until someone redeems it, the room does not exist. Sent to the wrong person, or seven days gone by, make another:

```sh
sudo -u teahouse teahouse-relay --root /var/lib/teahouse found wutong --name "梧桐里三号院" --address 203.0.113.7
```

### What the installer touches

| Touches | Leaves alone |
|---|---|
| Installs OpenSSH, git and ssh-keygen if missing | Other users |
| Puts the relay in `/usr/lib/teahouse/`, writable only by root all the way up | Any sshd setting outside `Match User teahouse` |
| Creates an unprivileged system user `teahouse`; all data lives in `/var/lib/teahouse` | Any port other than the one sshd already uses |
| Adds an sshd snippet that applies to the `teahouse` user only, then reloads sshd | |
| Turns on a daily integrity check | |

Running it again is safe. To upgrade, put the new `teahouse-relay` in place and run the same command.

If the server's ssh is busy with other things, or you prefer Docker:

```sh
docker build -f deploy/docker/Dockerfile -t teahouse-relay .
docker run -d --name teahouse -p 22:22 -v teahouse:/var/lib/teahouse --restart unless-stopped teahouse-relay
```

With port 22 taken, use `-p 2222:22`; the address becomes `teahouse@203.0.113.7:2222`. All data is in the `teahouse` volume.

## Step 3: becoming the host

In the app, tap "Join a room", paste the whole founding invitation (a whole chat message works too; the app finds the code), write a name, tap "Take my seat".

Three things happen at that moment:

1. When the app was first opened, it already generated a **device key** on this device. It never leaves the device, and nobody needs to see it.
2. Redeeming the invitation, the app hands the public half of the key to the house.
3. The house creates the room `wutong` and writes this key into the host's seat of the seating chart.

No account, no password. "Who you are" is "which key you hold". Chapter 5 explains why.

Each person in the chart has an id. It is taken from the ASCII letters and digits of the name: `Wang Li` becomes `wang-li`; a name with no ASCII letters gets `m1`, `m2` and so on. When I redeemed the invitation with the name "陈立", the id was `m1`. The id never changes; the name can change any time.

## Step 4: inviting people

The host taps "Invite someone to a seat", picks "Seat as" (guest, or steward: a room has at most one steward) and how long it is valid (1 to 30 days, 7 by default), and may suggest a name. "Create invitation", then "Copy invitation", gives a message like:

```text
You’re invited to the room “Wutong Lane No. 3”. Open Teahouse, choose “Join a room” and paste this whole message: TH-…@203.0.113.7
```

Send it to the courtyard's chat, or to one person. They paste it into the app, write their name, and take their seat.

- An invitation works once.
- A name belongs to its owner: the name the host suggested is only filled in; the invitee can change it.
- An invitation code is 80 random bits. The house limits redemptions: at most 30 attempts a minute from everyone together, at most 5 failures an hour per key. At 30 a minute, guessing one invitation takes 3.8 × 10¹⁶ years on average.

## Step 5: the first problem

The host (or the steward) taps "Raise a problem" under "Problems", writes a title and a text, then "Raise it in the room".

The text works best with three parts: now, goal, constraints. Wutong's 0001 reads:

> **Now** 42 spaces, 57 registered resident cars. From 19:00 every space is taken, about 8 of them long-term by outside cars.
> **Goal** By year end, every household can count on a place to park; outside cars take fewer than 2 spaces.
> **Constraints** No new paving; no extra fees from management; the owners’ committee must vote it through.

From now on every entry in the room faces a problem: this plan was written for 0001, this post was said under 0001. A guest who wants a new problem taps "Suggest a problem", which goes to the host to adopt.

## Close reading

The snippet the installer adds to sshd is this file. sshd is the program on the server that answers ssh connections and checks keys; chapter 3 starts from zero.

<!-- from deploy/sshd/teahouse.conf -->
```text
Match User teahouse
    AuthenticationMethods publickey
    PubkeyAuthentication yes
    PasswordAuthentication no
    KbdInteractiveAuthentication no
    PubkeyAcceptedAlgorithms ssh-ed25519
    AuthorizedKeysFile none
    AuthorizedKeysCommand /usr/lib/teahouse/teahouse-relay --root /var/lib/teahouse authorized-keys --key %k
```

**What it does**: the first line fences everything below to the single user `teahouse`. Then: keys only, no passwords; ed25519 keys only; and where to find out whether a key is known: not in a file, but by asking the relay every time.

**Why it is written this way**: the root account the keeper logs in with keeps every setting it had, so installing Teahouse cannot lock the keeper out. Because keys are looked up "by asking the relay every time", a change to the seating chart counts from the very next connection; there is no key list that can go stale.

The installer also has a check worth reading:

<!-- from deploy/install.sh -->
```sh
  [ "$1" = 0 ] || die "$d 不属于 root · not owned by root (sshd will refuse it)"
  case "$2" in *[2367]?|*?[2367]) die "$d 可被他人写入（权限 $2）· writable by group/others (sshd will refuse it)" ;; esac
```

**What it does**: from the relay's directory upwards, level by level: owned by root? writable by others? If any level fails, installation stops.

**Why it is written this way**: sshd runs the relay for every connection. Whoever could replace that program could decide who gets in. So sshd itself refuses to run a program with a directory on its path that others can write; it logs one line and then refuses every key. The installer checks before touching sshd, turning a failure found at midnight into one line at install time.

## Exercise

**On your own computer (Linux or WSL)**, from the repository root:

```sh
scripts/dev-stack.sh
```

It starts a relay locally, seeds six example rooms and opens the interface. A phone cannot reach WSL on your computer; to use it with a phone or with other people, the server above is needed.

**On a real server**, after installing:

```sh
sudo -u teahouse teahouse-relay --root /var/lib/teahouse list
sudo -u teahouse teahouse-relay --root /var/lib/teahouse check
```

**Result**: after the founding invitation is redeemed, `list` shows `wutong`; `check` prints a line with `ok`, the room's id, its number of seats and the host's id. A second device that redeems a guest invitation shows problem 0001.

## Day to day

| To | Do |
|---|---|
| See which rooms are open | `sudo -u teahouse teahouse-relay list` |
| Health check | `sudo -u teahouse teahouse-relay check` (also runs daily) |
| Who did what | `/var/lib/teahouse/log/audit.log`, one line per event |
| Refused logins, forwarding attempts | `journalctl -u ssh` |
| Back up | The whole of `/var/lib/teahouse`. Every member also holds a complete copy |
| Upgrade | Put the new `teahouse-relay` in place, run `install.sh` again |
| Open another room | The `found` command above, with another id |

## Five things every member should know

1. **Do not uninstall the app before you have a second device.** The device key is part of the app's data; uninstalling deletes it, and the device is no longer you. To update, install over the old version.
2. **Phone and computer can share one seat.** On a device that already has its seat, open "My devices", tap "Add a device" and get a pairing code; within 10 minutes, paste it on the new device under "Join a room". Every room you sit in comes along. Up to 5 devices per person.
3. **Lost a device?** Remove it under "My devices" on another one. It can no longer enter any of your rooms, and new commits signed with it are no longer accepted. Lost them all? Ask the host for a new invitation.
4. **Once removed from your seat**, the screen says "no longer seated". The copy on your device stays: you can read it and take it all with you, but no longer write.
5. **The data is yours.** Under "Archive", "Take the whole room with you" exports the whole history and all attachments.

## Not yet

- Content is not encrypted. The keeper can read every room in the house, so the house should belong to someone the members trust.
- When an invitation is redeemed, the device sees the house for the first time and remembers its "door plate" (host key). That first time is blind trust: if someone impersonated the house at that very moment, the device would remember the wrong plate. Chapter 14 covers the details and the way forward.
- Hosting (someone else runs the house, you only book a room) does not exist yet.

## Summary

**In a word**: opening.

**In a sentence**: one install command opens a house; one founding invitation creates a room and its host.

**In a paragraph**: ordinary people cannot and should not have to look after a server (premise). So everything on the server shrinks to one install command that can be run again and again; everything after it, taking seats, inviting, raising problems, is done in the app by pasting, with a key the device makes itself (design). So opening a room costs one rented server, and keeper and host can be two people without the keeper gaining any say over the room (consequence).

**New words**: house (the relay) · keeper · founding invitation · invitation · device key · member id · sshd · ed25519
