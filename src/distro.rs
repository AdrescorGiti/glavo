use std::fs;
use std::process::Command;

pub fn get_presets() -> Vec<String> {
    let mut presets = Vec::new();
    let mut distros = Vec::new();

    if let Ok(release_data) = fs::read_to_string("/etc/os-release") {
        distros.push(release_data.to_lowercase());
    }

    if fs::metadata("/bedrock/etc/os-release").is_ok() || Command::new("brl").arg("version").output().is_ok() {
        if let Ok(output) = Command::new("brl").arg("list").output() {
            let strata = String::from_utf8_lossy(&output.stdout).to_lowercase();
            for stratum in strata.lines() {
                distros.push(stratum.trim().to_string());
            }
        }
    }

    let mut is_arch = false; let mut is_deb = false; let mut is_fedora = false; 
    let mut is_suse = false; let mut is_void = false; let mut is_alpine = false;

    for content in distros {
        if content.contains("arch") || content.contains("id_like=arch") { is_arch = true; }
        if content.contains("debian") || content.contains("ubuntu") { is_deb = true; }
        if content.contains("fedora") { is_fedora = true; }
        if content.contains("opensuse") || content.contains("suse") { is_suse = true; }
        if content.contains("void") { is_void = true; }
        if content.contains("alpine") { is_alpine = true; }
    }

    // ==========================================
    // БАЗА T9
    // ==========================================
    presets.extend(vec![
        // Glavo Custom (Вернул transpety)
        "glavo transpety ", "glavo opacity ", "glavo textcolor ", "glavo font ", "glavo bg ", "glavo reset",
        "glavo search ", "glavo web ", "glavo weather", "glavo pax", "glavo kugoo",

        // Навигация и База
        "clear", "exit", "pwd", "cd ..", "cd ~", "cd -", "cd /var/log", "cd /etc", "cd /tmp", "dirs -v", "pushd", "popd",
        "ls -la", "ls -lh", "ls -lha", "ls -lt", "ls -lrth", "tree -L 2", "tree -L 3", "tree -aC", 
        "exa -la", "exa -lah --icons", "eza -la", "eza -lah --icons", "lsd -la",
        "cat", "tac", "bat", "less", "more", "head -n 20", "tail -f", "tail -n 50", "tail -n 100", "watch -n 1", "watch -n 2", "alias", "history",

        // Файлы, Директории и Синхронизация
        "cp -r", "cp -i", "cp -a", "mv -i", "rm -rf", "rm -i", "mkdir -p", "rmdir", "touch", "ln -s", "ln -sf",
        "rsync -avzh --progress", "rsync -ahP", "rsync -avz --delete",
        "find . -type f -name", "find / -type d -name", "find . -type f -mtime -7", "find . -empty",
        "fd -H", "fd -t f", "fd -t d", "fzf", "locate", "updatedb",
        "file", "stat", "md5sum", "sha256sum", "diff -u", "cmp", "tee", "xargs -I {}", 

        // Парсинг Текста
        "grep -irn", "grep -E", "grep -v", "grep -c", "rg -i", "rg -l", "rg -v", 
        "awk '{print $1}'", "awk -F: '{print $1}'", "sed -i 's///g'", "sed -n '1,5p'",
        "cut -d: -f1", "cut -d, -f2", "sort -n", "sort -nr", "sort -k2 -n", "uniq -c", "uniq -c | sort -nr", 
        "tr -d", "tr 'a-z' 'A-Z'", "wc -l", "wc -c", "jq '.'", "jq -r '.[]'",

        // Системные Мониторы и Железо
        "htop", "btop", "top", "glances", "atop", "nmon", "tload",
        "neofetch", "fastfetch", "cmatrix", "cbonsai", "pipes.sh",
        "ps aux | grep", "ps -ef", "pidof", "pgrep -f", "kill -9", "killall -9", "pkill -f", 
        "uptime", "w", "who", "whoami", "id", "last", "lastb",
        "lsof -i", "lsof -i :80", "strace -p", "strace -e open", 
        "vmstat 1", "iostat -xz 1", "sar -n DEV 1", "free -h", "free -m", "watch -n 1 free -m",
        "lscpu", "lsusb", "lsusb -tv", "lspci", "lspci -nnk", "lshw -short", "lshw -c network", "hwinfo --short", 
        "dmidecode -t memory", "dmidecode -t system", "inxi -Fzx", "upower -i", "acpi -V", "sensors", "smartctl -a /dev/sda",

        // Права, Юзеры и Безопасность
        "chmod +x", "chmod -R 755", "chmod -R 644", "chmod 777", "chmod u+x",
        "chown -R root:root", "chown -R", "chattr +i", "chattr -i", "lsattr",
        "sudo su -", "su -", "passwd", "usermod -aG", "useradd -m -s /bin/bash", "groupadd", "chsh -s", "visudo", "groups",

        // Диски и Файловые Системы
        "df -hT", "df -i", "du -sh *", "du -h --max-depth=1", "ncdu", "gdu", 
        "lsblk -f", "blkid", "fdisk -l", "cfdisk", "cgdisk", "parted -l", "parted /dev/sda print",
        "mount -t", "mount -o loop", "umount -l", "umount -a",
        "mkfs.ext4", "mkfs.xfs", "mkfs.btrfs", "mkfs.fat -F32", "mkswap", "swapon -a", "swapoff -a",
        "fsck -y", "e2fsck -f", "tune2fs -l", "resize2fs",
        "btrfs subvolume create", "btrfs subvolume list", "btrfs subvolume delete", "btrfs scrub start", "btrfs filesystem df /", "btrfs device stats",
        "zpool status -v", "zpool scrub", "zpool list", "zfs list",
        "pvcreate", "vgcreate", "lvcreate -L", "pvs", "vgs", "lvs", "lvdisplay",

        // Systemd и Журналы
        "systemctl start", "systemctl stop", "systemctl restart", "systemctl reload", "systemctl status",
        "systemctl enable --now", "systemctl disable --now", "systemctl daemon-reload", "systemctl mask", "systemctl unmask",
        "systemctl list-units --type=service", "systemctl list-units --failed", "systemctl list-timers --all",
        "systemd-analyze", "systemd-analyze blame", "systemd-analyze critical-chain",
        "journalctl -u", "journalctl -xe", "journalctl -f", "journalctl -b 0", "journalctl -p 3 -xb", 
        "journalctl --vacuum-time=7d", "journalctl --vacuum-size=500M",
        "dmesg -w", "dmesg -T", "dmesg | grep -i error",

        // Сети, Интернет и SSH
        "ping -c 4 8.8.8.8", "ping -c 4 1.1.1.1", "ping google.com", 
        "ip a", "ip link", "ip link set dev eth0 up", "ip route", "ip n", "ifconfig", "iwconfig",
        "netstat -tulpn", "netstat -plntu", "ss -tulpn", "ss -s", 
        "nmap -A", "nmap -sC -sV", "nmap -p-", "nmap -sV -sC -p- -T4", 
        "curl -O", "curl -I", "curl -L", "curl -sSL", "wget -c", "wget -qO-", "traceroute", "mtr", "dig", "dig +short", "nslookup",
        "ufw status verbose", "ufw enable", "ufw allow", "ufw reload", 
        "iptables -L -n -v", "iptables -t nat -L", "iptables -F", 
        "nmcli dev wifi list", "nmcli conn up", "nmcli conn show", "nmtui",
        "ssh -p", "ssh -i", "ssh-keygen -t ed25519 -C", "ssh-keygen -t rsa -b 4096", "ssh-copy-id", 
        "scp -r", "sftp", "nc -lvnp", "telnet", "socat", "iperf3 -s", "iperf3 -c", 
        "tcpdump -i any -nn", "tcpdump -i any -nn -s0 -w capture.pcap", "tshark",
        "fail2ban-client status", "wg-quick up", "wg-quick down", "wg show", "openssl req -x509",

        // Архивы и Сжатие
        "tar -czvf", "tar -xzvf", "tar -cjvf", "tar -xjvf", "tar -cJvf", "tar -xJvf", 
        "zip -r", "unzip", "gzip -d", "gunzip", "xz -d", "7z x", "7z a", "unrar x",

        // Разработка (Git)
        "git clone", "git status", "git add .", "git commit -m", "git commit -am", 
        "git push origin main", "git push origin master", "git push --force", 
        "git pull", "git pull --rebase", "git log --oneline --graph --all", "git reflog",
        "git branch -a", "git checkout -b", "git switch", "git switch -c", "git restore",
        "git merge", "git rebase -i HEAD~3", "git cherry-pick", "git reset --hard HEAD", "git reset --soft HEAD~1", 
        "git stash", "git stash pop", "git fetch --all --prune", "git diff", "git diff --staged",
        "git config --global user.name", "git config --global user.email", "git tag -a",

        // Разработка (Docker, Podman, K8s)
        "docker ps -a", "docker images", "docker pull", "docker run -it -d -p", "docker exec -it", "docker exec -it bash",
        "docker rm -f", "docker rmi -f", "docker rm $(docker ps -a -q)", "docker logs -f", "docker logs -f --tail 100", 
        "docker network ls", "docker volume ls", "docker system prune -af", "docker system prune -a --volumes",
        "docker compose up -d", "docker compose up -d --build", "docker compose down", "docker compose logs -f", "docker build -t",
        "podman ps -a", "podman images", "podman run -it", "podman rm -f", "podman rmi -f", "podman machine init",
        "kubectl get pods -A", "kubectl get nodes", "kubectl get svc", "kubectl logs -f", "kubectl describe pod", 
        "kubectl apply -f", "kubectl delete -f", "kubectl exec -it", "helm ls", "helm upgrade --install",

        // Разработка (Языки и Тулы)
        "cargo run", "cargo build --release", "cargo add", "cargo update", "cargo check", "cargo clippy", "rustc", "rustup update", "rustup default stable",
        "python3 -m venv venv", "python3 -m http.server 8000", "pip install -r requirements.txt", "pip install --user -U", "pip freeze", "source venv/bin/activate",
        "node", "nvm install node", "nvm use node", "npm install", "npm run dev", "npm run build", "npm update", "npx", 
        "yarn add", "yarn dev", "yarn build", "pnpm install", "pnpm dev",
        "go run .", "go build -o", "go mod tidy", "golangci-lint run",
        "gcc -o", "g++ -o", "make -j4", "make clean", "cmake ..", "cmake --build .",
        "php -S localhost:8080", "composer install", "composer update",

        // Мультимедиа и Изображения
        "ffmpeg -i", "ffmpeg -vcodec copy -acodec copy", "ffmpeg -i input.mp4 -c:v libx264 -crf 23 output.mp4", 
        "magick convert", "imv", "sxiv", "feh", 
        "yt-dlp -f bestvideo+bestaudio", "yt-dlp -x --audio-format mp3", "yt-dlp --extract-audio --audio-format flac",
        "mpv", "vlc",

        // Bedrock Linux
        "brl status", "brl fetch", "brl list", "brl update", "strat -r", "pmm",

        // Игры и Прочее
        "openvpn --config redvpn.ovpn", "steam -applaunch", "steam-runtime", "proton", "wine", "winetricks", "protontricks", "gamemoderun", "gamescope"
    ].into_iter().map(String::from));

    if is_arch {
        presets.extend(vec![
            "pacman -Syu", "pacman -Syyu", "pacman -Ss", "pacman -S", "pacman -Rns", "pacman -Qdt", "pacman -Qe",
            "pacman -Qi", "pacman -Ql", "pacman -Scc", "pacman -Fy", "pacman -F", "pacman -Sii", 
            "sudo pacman -Syu", "sudo pacman -S", "sudo pacman -Rns", "paccache -rk1", "paccache -r",
            "yay -Syu", "yay -Sua", "yay -Ss", "yay -S", "yay -Rns", "yay -Yc", "yay -Ps", "yay -Scc", "yay -Pg",
            "paru -Syu", "paru -S", "paru -Yc", 
            "makepkg -si", "makepkg -sric", "makepkg -g >> PKGBUILD",
            "reflector --latest 5 --sort rate --save /etc/pacman.d/mirrorlist", "downgrade"
        ].into_iter().map(String::from));
    }
    if is_deb {
        presets.extend(vec![
            "sudo apt update", "sudo apt upgrade -y", "sudo apt full-upgrade", "sudo apt install", 
            "sudo apt search", "sudo apt remove --purge", "sudo apt autoremove -y", "sudo apt purge",
            "apt search", "apt show", "apt policy", "apt-cache search", "apt-file search", "apt-mark showmanual",
            "dpkg -i", "dpkg -l | grep", "dpkg-reconfigure", "sudo add-apt-repository ppa:", "sudo add-apt-repository --remove ppa:"
        ].into_iter().map(String::from));
    }
    if is_fedora {
        presets.extend(vec![
            "sudo dnf update", "sudo dnf upgrade --refresh", "sudo dnf install", "sudo dnf search", 
            "sudo dnf remove", "sudo dnf clean all", "sudo dnf autoremove",
            "dnf history", "dnf history undo", "dnf info", "dnf provides", "dnf repolist", "dnf makecache"
        ].into_iter().map(String::from));
    }
    if is_suse {
        presets.extend(vec![
            "sudo zypper ref", "sudo zypper dup", "sudo zypper in", "sudo zypper se", 
            "sudo zypper rm", "sudo zypper up", "zypper info", "zypper lr -d", "zypper clean", "sudo zypper install --no-recommends"
        ].into_iter().map(String::from));
    }
    if is_void {
        presets.extend(vec![
            "sudo xbps-install -Su", "sudo xbps-install", "xbps-query -Rs", "xbps-query -l", 
            "sudo xbps-remove -R", "sudo xbps-remove -O", "vkpurge rm all",
            "vsv status", "vsv enable", "vsv start", "vsv stop", "vsv restart", "sudo xbps-pkgdb -a"
        ].into_iter().map(String::from));
    }
    if is_alpine {
        presets.extend(vec![
            "sudo apk update", "sudo apk upgrade", "sudo apk update && sudo apk upgrade", 
            "sudo apk add", "sudo apk add --no-cache", "sudo apk del", 
            "apk search", "apk search -v", "apk info", "apk info -a"
        ].into_iter().map(String::from));
    }

    presets.sort();
    presets.dedup();
    presets
}
