// Application Android minimale : une NativeActivity qui charge libneonforge.so
// (compilée depuis Rust par cargo-ndk dans src/main/jniLibs). Aucun code Java/Kotlin.
plugins {
    id("com.android.application")
}

val versionCodeProp = (project.findProperty("neonVersionCode") as String?)?.toInt() ?: 1
val versionNameProp = (project.findProperty("neonVersionName") as String?) ?: "0.1.0-dev"

android {
    namespace = "com.primogames.neonforge"
    compileSdk = 35

    defaultConfig {
        applicationId = "com.primogames.neonforge"
        minSdk = 26
        targetSdk = 35
        versionCode = versionCodeProp
        versionName = versionNameProp
        ndk {
            abiFilters += listOf("arm64-v8a")
        }
    }

    // Clé de test commune et versionnée : chaque nouvel APK s'installe par-dessus
    // le précédent sans désinstaller (et sans perdre son profil / ses mondes).
    signingConfigs {
        create("dev") {
            storeFile = file("../dev.keystore")
            storePassword = "neonforge"
            keyAlias = "neonforge"
            keyPassword = "neonforge"
        }
    }

    buildTypes {
        getByName("release") {
            isMinifyEnabled = false
            signingConfig = signingConfigs.getByName("dev")
        }
        getByName("debug") {
            signingConfig = signingConfigs.getByName("dev")
        }
    }

    packaging {
        jniLibs {
            // Bibliothèque compressée dans l'APK : téléchargement ~3x plus léger.
            useLegacyPackaging = true
        }
    }
}
