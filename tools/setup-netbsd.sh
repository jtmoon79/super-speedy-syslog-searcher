#!/usr/bin/env bash
#
# netbsd-setup.sh
#
# Steps to setup a new NetBSD environment for basic development.
# Useful for when I rent an NetBSD machine to check stuff in this project.
#
# Tested on NetBSD 10.1 provided by virtua.cloud

set -euo pipefail

cd ~

set -x

export LC_ALL=C

fail()
{
    printf '%s\n' "$*" >&2
    exit 1
}

readonly MOUNT_DATA=/data

check_mountpoint()
{
    local mounts contents

    mounts=$(mount)
    awk '$1 == "/dev/ld0a" && $3 == "/" { ok=1 }
         END { exit !ok }' <<< "$mounts" ||
        fail "Root is not /dev/ld0a."


    if awk '$3 == "$MOUNT_DATA" { found=1 }
            END { exit !found }' <<< "$mounts"; then
        fail "$MOUNT_DATA is already mounted."
    fi

    [[ ! -L "$MOUNT_DATA" ]] || fail "$MOUNT_DATA must not be a symbolic link."
    if [[ -e "$MOUNT_DATA" ]]; then
        [[ -d "$MOUNT_DATA" ]] || fail "$MOUNT_DATA is not a directory."
        contents=$(ls -A "$MOUNT_DATA")
        [[ -z $contents ]] || fail "$MOUNT_DATA is not empty."
    fi

    if awk '$1 !~ /^#/ && ($1 == "/dev/ld0e" || $2 == "$MOUNT_DATA") { found=1 }
            END { exit !found }' /etc/fstab; then
        fail "/etc/fstab already references $MOUNT_DATA or /dev/ld0e."
    fi
}

check_label()
{
    local expected_total=$1
    local with_data=$2

    awk -v total="$expected_total" -v extra="$with_data" '
        $1 == "bytes/sector:" { sector=($2 == 512) }
        $1 == "total" && $2 == "sectors:" { capacity=($3 == total) }
        $1 ~ /^[a-p]:$/ {
            n++
            if ($1 == "a:")
                a=($2 == 41940992 && $3 == 2048 && $4 == "4.2BSD")
            if ($1 == "c:")
                c=($2 == total-2048 && $3 == 2048 && $4 == "unused")
            if ($1 == "d:")
                d=($2 == total && $3 == 0 && $4 == "unused")
            if ($1 == "e:")
                e=($2 == 125829120 && $3 == 41943040 && $4 == "4.2BSD")
        }
        END { exit !(sector && capacity && a && c && d &&
                     n == 3+extra && (!extra || e)) }
    '
}

setup_disk()
{
    local disk=ld0
    local total=167772160
    local old_total=41943040
    local start=2048
    local data_size=$((total - old_total))
    local container_size=$((total - start))
    local map raw_label label answer backup mounts

    # NetBSD/amd64 reserves c and d; use e for $MOUNT_DATA.
    [[ -b /dev/ld0e && -c /dev/rld0e ]] ||
        fail "Missing device nodes; first run: (cd /dev && sh MAKEDEV ld0)"

    check_mountpoint

    # Require the original MBR layout with no GPT or other partitions.
    map=$(gpt show "$disk")
    awk '
        $1 ~ /^[0-9]+$/ {
            n++
            if (n == 1) ok1=($1 == 0 && $2 == 1 && $3 == "MBR")
            if (n == 2) ok2=($1 == 1 && $2 == 2047 && $3 == "Unused")
            if (n == 3) ok3=($1 == 2048 && $2 == 41940992 &&
                            $3 == 1 && $4 == "MBR" && $5 == "part" &&
                            $6 == 169 && $7 == "(active)")
            if (n == 4) ok4=($1 == 41943040 && $2 == 125829120 &&
                            $3 == "Unused")
        }
        END { exit !(n == 4 && ok1 && ok2 && ok3 && ok4) }
    ' <<< "$map" ||
        fail "Disk layout differs from the supplied 80 GiB MBR disk."

    raw_label=$(disklabel -r "$disk")
    label=$(disklabel "$disk")
    check_label "$old_total" 0 <<< "$raw_label" ||
        fail "On-disk label differs from the supplied original layout."
    check_label "$old_total" 0 <<< "$label" ||
        fail "In-core label differs from the supplied original layout."

    echo "This adds a 60 GiB /dev/ld0e filesystem, leaving root unchanged."
    echo "Back up important data first. Do not run other disk tools concurrently."
    read -r -p "Type YES to write the partition tables and format ld0e: " answer
    [[ $answer == YES ]] || fail "Cancelled."

    umask 077
    backup=$(mktemp -d /var/backups/netbsd-data.XXXXXX)
    echo "Backups retained in: $backup"
    printf '%s\n' "$raw_label" > "$backup/disklabel.before"
    printf '%s\n' "$label" > "$backup/disklabel.in-core.before"
    fdisk "$disk" > "$backup/fdisk.before"
    dd if=/dev/rld0d of="$backup/mbr.before" bs=512 count=1
    cp -p /etc/fstab "$backup/fstab.before"

    # Preserve root's in-core filesystem parameters while growing c and d.
    awk -v total="$total" -v size="$data_size" '
        /^total sectors:/ { print "total sectors: " total; next }
        /^sectors\/cylinder:/ { spc=$2 }
        /^cylinders:/ { print "cylinders: " int(total/spc); next }
        /^[0-9]+ partitions:/ { print "5 partitions:"; next }
        $1 == "c:" {
            printf " c: %d 2048 unused 0 0\n", total-2048
            next
        }
        $1 == "d:" {
            printf " d: %d 0 unused 0 0\n", total
            next
        }
        { print }
        END { printf " e: %d 41943040 4.2BSD 2048 16384 0\n", size }
    ' <<< "$label" > "$backup/disklabel.new"

    check_label "$total" 1 < "$backup/disklabel.new" ||
        fail "Generated disklabel failed validation."

    fdisk -f -u -0 -s "169/$start/$container_size" "$disk"

    map=$(gpt show "$disk")
    awk -v size="$container_size" '
        $1 ~ /^[0-9]+$/ {
            n++
            if (n == 1) a=($1 == 0 && $2 == 1 && $3 == "MBR")
            if (n == 2) b=($1 == 1 && $2 == 2047 && $3 == "Unused")
            if (n == 3) c=($1 == 2048 && $2 == size && $3 == 1 &&
                          $4 == "MBR" && $5 == "part" && $6 == 169 &&
                          $7 == "(active)")
        }
        END { exit !(n == 3 && a && b && c) }
    ' <<< "$map" ||
        fail "MBR update did not produce the expected layout."

    # Update both the kernel's label and the label on disk.
    disklabel -R "$disk" "$backup/disklabel.new"

    label=$(disklabel "$disk")
    raw_label=$(disklabel -r "$disk")
    check_label "$total" 1 <<< "$label" ||
        fail "In-core label verification failed."
    check_label "$total" 1 <<< "$raw_label" ||
        fail "On-disk label verification failed."

    newfs -O 2 /dev/rld0e
    mkdir -p $MOUNT_DATA
    mount -t ffs /dev/ld0e $MOUNT_DATA

    mounts=$(mount)
    awk '$1 == "/dev/ld0e" && $3 == "$MOUNT_DATA" { ok=1 }
         END { exit !ok }' <<< "$mounts" ||
        fail "$MOUNT_DATA mount verification failed."

    printf '%s\n' '/dev/ld0e $MOUNT_DATA ffs rw 1 2' >> /etc/fstab
    df -h $MOUNT_DATA
    echo "Created and mounted $MOUNT_DATA; no reboot required."
}

main()
{
    local cmd

    [[ $(id -u) == 0 ]] || fail "Run as root."
    [[ $(uname -s) == NetBSD && $(uname -m) == amd64 ]] ||
        fail "This script is only for NetBSD/amd64."

    for cmd in fdisk disklabel gpt newfs mount awk mktemp dd cp ls df; do
        command -v "$cmd" >/dev/null || fail "Missing command: $cmd"
    done

    setup_disk
}

main "$@"

SWAP=$MOUNT_DATA/swap0
if [ ! -f "$SWAP" ]; then
    dd if=/dev/zero of="$SWAP" bs=1048576 count=16000
    chmod 600 "$SWAP"
    swapctl -a "$SWAP"
    swapctl -l
    echo "
$SWAP none swap sw 0 0" >> /etc/fstab
fi

# test network connectivity before package updates
ping -c 1 8.8.8.8
ping -c 1 www.google.com

export PKG_PATH="https://cdn.NetBSD.org/pub/pkgsrc/packages/NetBSD/$(uname -m)/$(uname -r)/All/"
# install packages
pkgin -y install \
    bash \
    curl \
    gcc14 \
    gcc14-libs \
    git \
    htop \
    python \
    rust \
    tree \

# cargo build will fail with:
#     /usr/bin/ld: Shared object "libgnuctf.so.0" not found
# and then
#     /usr/bin/ld: cannot find crt0.o: No such file or director
# so manually install the missing files

work=$(mktemp -d /tmp/netbsd-comp.XXXXXXXX)
cd "$work"
url="https://archive.netbsd.org/pub/NetBSD-archive/NetBSD-$(uname -r)/$(uname -m)/binary/sets"
ftp -4 "$url/comp.tar.xz"
ftp -4 "$url/SHA512"
grep -F 'SHA512 (comp.tar.xz) = ' SHA512 > comp.sha512
sha512 -c comp.sha512
# XXX: this overwrites a lot of files
tar -xvpf comp.tar.xz -C /
ldd /usr/bin/ld
cd -
rm -rf "$work"

curl --silent 'https://raw.githubusercontent.com/jtmoon79/dotfiles/master/install.sh' | bash --norc --noprofile

git clone 'https://github.com/jtmoon79/super-speedy-syslog-searcher.git'
echo "Recommended build command:

(nice -n 19 cargo build --release --locked --ignore-rust-version 2>&1 | tee /tmp/out) &

"
export PATH=${PATH}:/usr/pkg/gcc14/bin/

exec bash --login
