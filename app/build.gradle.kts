plugins {
    id("com.android.application")
}

android {
    namespace = "dev.download.app"
    compileSdk {
        version = release(37)
    }
    ndkVersion = "29.0.14206865"

    defaultConfig {
        applicationId = "dev.download.app"
        minSdk = 29
        targetSdk = 36
        versionCode = 2
        versionName = "0.2.0"
        ndk {
            abiFilters += listOf("arm64-v8a", "x86_64")
        }
    }

    buildTypes {
        release {
            isMinifyEnabled = false
        }
    }

    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }

    sourceSets {
        getByName("main") {
            jniLibs.directories.add(layout.buildDirectory.dir("rustJniLibs").get().asFile.path)
            // The in-app screens: web/app/ copied in by syncWebUi below, served from assets/ui/.
            assets.directories.add(layout.buildDirectory.dir("generated/webui").get().asFile.path)
            res.directories.add(layout.buildDirectory.dir("generated/sounds/res").get().asFile.path)
        }
    }
}

// Package the shared web screens (web/app/, without its notes) as assets/ui/. A checkout without
// web/app/index.html still builds: the host then shows a plain dark page.
val webApp = rootProject.layout.projectDirectory.dir("web/app")
val syncWebUi = tasks.register<Sync>("syncWebUi") {
    from(webApp) {
        exclude("**/*.md")
        exclude("**/.*")
        exclude("assets/sounds/**") // the app plays these itself, from res/raw
    }
    into(layout.buildDirectory.dir("generated/webui/ui"))
}
tasks.named("preBuild") { dependsOn(syncWebUi) }

// The interface sounds (docs/UX-GUIDE.md 6): one copy in Git, under the web app.
val syncSounds = tasks.register<Sync>("syncSounds") {
    from(webApp.dir("assets/sounds")) {
        include("*.wav")
        rename { it.replace('-', '_') } // resource names allow no hyphen
    }
    into(layout.buildDirectory.dir("generated/sounds/res/raw"))
}
tasks.named("preBuild") { dependsOn(syncSounds) }

// Build the shared Rust engine (rust/android) for each ABI with cargo-ndk.
// Needs rustup targets aarch64-linux-android and x86_64-linux-android plus `cargo install cargo-ndk`.
val rustDir = rootProject.layout.projectDirectory.dir("rust")
val rustOut = layout.buildDirectory.dir("rustJniLibs")
val ndkDir = androidComponents.sdkComponents.ndkDirectory
val cargoBuild = tasks.register<Exec>("cargoBuild") {
    val home = System.getProperty("user.home")
    workingDir = rustDir.asFile
    environment("ANDROID_NDK_HOME", ndkDir.get().asFile.absolutePath)
    environment("PATH", "$home/.cargo/bin:${System.getenv("PATH")}")
    commandLine(
        "cargo", "ndk", "-t", "arm64-v8a", "-t", "x86_64", "-P", "29",
        "-o", rustOut.get().asFile.absolutePath,
        "build", "--release", "-p", "download-android",
    )
    inputs.dir(rustDir.dir("engine/src"))
    inputs.dir(rustDir.dir("android/src"))
    inputs.files(rustDir.file("Cargo.toml"), rustDir.file("Cargo.lock"), rustDir.file("engine/Cargo.toml"), rustDir.file("android/Cargo.toml"))
    outputs.dir(rustOut)
}
tasks.named("preBuild") { dependsOn(cargoBuild) }

dependencies {
    implementation("androidx.work:work-runtime:2.12.0")
    implementation("androidx.webkit:webkit:1.14.0")
    implementation("androidx.core:core-splashscreen:1.0.1")
    testImplementation("junit:junit:4.13.2")
    // The real org.json for JVM tests (android.jar's copy is a stub there).
    testImplementation("org.json:json:20250517")
}
