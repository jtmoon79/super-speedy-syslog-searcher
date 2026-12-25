#!/usr/bin/env bash
#
# openbsd-setup.sh
#
# Steps to setup a new OpenBSD environment for basic development.
# Useful for when I rent an OpenBSD machine to check stuff in this project.
#
# Tested on OpenBSD 7.9 provided by virtua.cloud

set -euo pipefail

cd ~

fail()
{
    echo "$*" >&2
    exit 1
}

[[ "$(id -u)" -eq 0 ]] || fail "Run this script as root."

readonly EXTRA_DISK_MOUNT=/data

function setup_disk() {
    local disk=sd0
    local duid=f6a77471660bdf1f
    local mountpoint="$EXTRA_DISK_MOUNT"

    local fdisk_before
    fdisk_before=$(fdisk -v "$disk")
    printf '%s\n' "$fdisk_before" | awk '
        $1 == "0:"  { e0 = ($2 == "00") }
        $1 == "1:"  { e1 = ($2 == "00") }
        $1 == "2:"  { e2 = ($2 == "00") }
        $1 == "*3:" { e3 = ($2 == "A6") }
        END { exit !(e0 && e1 && e2 && e3) }
    ' || fail "Unexpected MBR layout; stopping."
    printf '%s\n' "$fdisk_before" | grep -Eq '^\*3:[[:space:]]+A6.*\[ *64:[[:space:]]*41942976 *\][[:space:]]+OpenBSD$' ||
        fail "OpenBSD MBR partition is not in the expected original state."

    local label_before
    label_before=$(disklabel -h "$disk")
    printf '%s\n' "$label_before" | grep -Eq "^duid:[[:space:]]*$duid$" ||
        fail "Unexpected disk DUID; stopping."
    printf '%s\n' "$label_before" | grep -Eq '^boundend:[[:space:]]*41943040$' ||
        fail "Disklabel boundary is not in the expected original state."
    printf '%s\n' "$label_before" | grep -Eq '^[[:space:]]+a:[[:space:]]+20\.0G[[:space:]]+64[[:space:]]+4\.2BSD' ||
        fail "Root partition layout is not as expected."
    if printf '%s\n' "$label_before" | grep -Eq '^[[:space:]]+d:'; then
        fail "Partition d already exists; stopping to avoid overwriting it."
    fi

    if mount | grep -Eq "[[:space:]]on[[:space:]]$mountpoint([[:space:]]|$)"; then
        fail "$mountpoint is already mounted; stopping."
    fi
    if [[ -d "$mountpoint" ]] && [[ -n "$(ls -A "$mountpoint")" ]]; then
        fail "$mountpoint is not empty; stopping."
    fi
    if awk '$1 !~ /^#/ && $2 == "/data" { found=1 } END { exit !found }' /etc/fstab; then
        fail "An /etc/fstab entry for /data already exists; stopping."
    fi

    echo "This will resize the MBR partition, create sd0d, and format it."
    echo "Formatting sd0d will erase all data on that partition."
    printf "Type YES to continue: "
    local answer
    read answer
    [[ "$answer" = 'YES' ]] || fail "Cancelled."

    fdisk -e "$disk" <<'EOF'
edit 3



*
write
exit
EOF

    local fdisk_after
    fdisk_after=$(fdisk -v "$disk")
    printf '%s\n' "$fdisk_after" |
        grep -Eq '^\*3:[[:space:]]+A6.*\[ *64:[[:space:]]*125829056 *\][[:space:]]+OpenBSD$' ||
        fail "MBR partition did not reach the expected size; stopping."

    disklabel -E "$disk" <<'EOF'
b

*
r
a d

*

w
q
EOF

    local label_after
    label_after=$(disklabel -h "$disk")
    printf '%s\n' "$label_after" | grep -Eq '^boundend:[[:space:]]*125829120$' ||
        fail "Disklabel boundary did not expand as expected; stopping."
    printf '%s\n' "$label_after" | grep -Eq '^[[:space:]]+d:.*4\.2BSD' ||
        fail "Partition d was not created as 4.2BSD; stopping."

    newfs "${disk}d"
    mkdir -p "$mountpoint"
    mount "/dev/${disk}d" "$mountpoint"
    local fstab_entry
    fstab_entry="${duid}.d $mountpoint ffs rw 1 2"
    printf '%s\n' "$fstab_entry" >> /etc/fstab

    echo "Created and mounted /dev/${disk}d at $mountpoint."
}

setup_disk

set -x

SWAP=$EXTRA_DISK_MOUNT/swap0
if [ ! -f "$SWAP" ]; then
    dd if=/dev/zero of="$SWAP" bs=1M count=16000
    chmod 600 "$SWAP"
    swapctl -a "$SWAP"
    swapctl -l
    echo "
$SWAP none swap sw 0 0" >> /etc/fstab
fi

# test network connectivity before package updates
ping -c 1 8.8.8.8
ping -c 1 www.google.com

# install packages
pkg_add \
    bash \
    curl \
    gcc \
    git \
    htop \
    python \
    rust \
    tree \

curl --silent 'https://raw.githubusercontent.com/jtmoon79/dotfiles/master/install.sh' | bash --norc --noprofile

git clone 'https://github.com/jtmoon79/super-speedy-syslog-searcher.git'

echo "Recommended build command:

(nice -n 19 cargo build --release --locked --ignore-rust-version 2>&1 | tee /tmp/out) &

"

exec bash --login
