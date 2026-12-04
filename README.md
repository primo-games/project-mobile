# NEON·FORGE

Jeu d'auto-usinage en réseau, mobile d'abord, en Rust. Monde ouvert vu de dessus
(2.5D), tout en géométrie, esthétique néon aux couleurs pastel. Aucun asset externe :
tout est généré par le code.

## Télécharger l'APK

Chaque push déclenche le workflow **Build** (GitHub Actions) qui publie une Release
**« Itération N »** avec `neonforge.apk`. Depuis le téléphone, ouvre la page
*Releases* du dépôt, télécharge `neonforge.apk` et installe-le (autoriser les
« sources inconnues » la première fois). Toutes les itérations sont signées avec la
même clé de test (`android/dev.keystore`), donc chaque APK s'installe par-dessus le
précédent sans perdre son profil ni ses mondes.

## Jouer

- **Solo** : un serveur tourne dans l'application, uniquement pour toi. Ton monde est
  sauvegardé sur le téléphone.
- **Héberger (réseau local)** : ton téléphone devient le serveur. Les autres, sur le
  même Wi-Fi, le voient dans *Rejoindre* (ou tapent l'adresse affichée en haut de
  ton écran).
- **Rejoindre** : parties trouvées sur le réseau local, ou adresse d'un serveur
  dédié (`192.168.1.20` ou `mon.serveur:7878`).

Écran en portrait. Commandes : joystick tactile (pose le doigt n'importe où et glisse). Sur PC : ZQSD /
WASD / flèches, ou clic-glisser.

À ta première arrivée dans un monde, tu apparais à un point aléatoire, près des
autres joueurs (60 à 160 m d'un joueur connecté ou d'un monument existant), jamais
collé au monument de quelqu'un d'autre. Ce point est marqué par **ton monument
d'origine** : une structure unique, dont la forme et les couleurs viennent de ton
identité. Un faisceau lumineux le rend visible de loin, et une flèche au bord de
l'écran t'y ramène.

## Serveur dédié

```sh
cargo run --release -p neon_server -- --port 7878 --name "Mon monde" --data ./server-data
```

Un serveur = une instance de monde (sauvegardée dans `server-data/world.bin`). Le
binaire Linux est aussi attaché à chaque Release. Pour qu'un APK propose un
« Serveur public », définis la variable de dépôt `NEON_DEFAULT_SERVER`
(ex. `ws://mon.serveur:7878`).

## Développement

```sh
cargo run -p neonforge            # client desktop
cargo test -p neon_shared -p neon_server
```

APK en local (SDK + NDK Android requis) :

```sh
cargo install cargo-ndk
cargo ndk -t arm64-v8a -P 26 -o android/app/src/main/jniLibs build --release -p neonforge
gradle -p android assembleRelease   # → android/app/build/outputs/apk/release/
```

Voir [ARCHITECTURE.md](ARCHITECTURE.md).
