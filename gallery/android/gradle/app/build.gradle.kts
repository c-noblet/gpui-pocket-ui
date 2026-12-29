// Modified by gpui-pocket (c-noblet/gpui-pocket).
// App module of the gallery. The Rust library is built first with cargo-ndk
// into src/main/jniLibs (see ../../../build.sh).

import groovy.json.JsonSlurper

plugins {
    id("com.android.application")
}

// The Java sources of gpui-pocket come from the checkout cargo builds it from.
val galleryDir: File = rootProject.projectDir.parentFile.parentFile
val pocketDir: File = run {
    val metadata = providers.exec {
        workingDir = galleryDir
        commandLine("cargo", "metadata", "--format-version", "1")
    }.standardOutput.asText.get()
    val packages = (JsonSlurper().parseText(metadata) as Map<*, *>)["packages"] as List<*>
    val pocket = packages.map { it as Map<*, *> }.single { it["name"] == "gpui-pocket" }
    File(pocket["manifest_path"] as String).parentFile
}

android {
    namespace = "io.github.c_noblet.gpui_pocket_ui.gallery"
    compileSdk = 34

    defaultConfig {
        applicationId = "io.github.c_noblet.gpui_pocket_ui.gallery"
        minSdk = 26          // Vulkan 1.0 is mandatory from API 26+
        targetSdk = 34
        versionCode = 1
        versionName = "1.0.0"

        // Tell NativeActivity which .so to load.
        // This must match the cdylib / example output name.
        ndk {
            abiFilters += listOf("arm64-v8a")
        }

        // Forward the library name to the manifest via a placeholder.
        manifestPlaceholders["nativeLibraryName"] = "gpui_pocket_ui_gallery"
    }

    buildTypes {
        release {
            isMinifyEnabled = false
            proguardFiles(
                getDefaultProguardFile("proguard-android-optimize.txt"),
                "proguard-rules.pro"
            )
        }
        debug {
            isDebuggable = true
            isJniDebuggable = true
        }
    }

    // We do NOT use CMake / ndk-build — the native library is compiled
    // externally via cargo-ndk and placed directly into jniLibs.
    //
    // Disable the built-in native build system so Gradle doesn't look for
    // a CMakeLists.txt or Android.mk.
    externalNativeBuild {
        // Intentionally left empty.
    }

    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_1_8
        targetCompatibility = JavaVersion.VERSION_1_8
    }

    // The pre-built .so files, and the Java natives of gpui-pocket: the core, and
    // the packages the gallery and Pocket UI turn on.
    sourceSets {
        getByName("main") {
            jniLibs.srcDirs("src/main/jniLibs")
            java.srcDir(File(pocketDir, "src/android/java"))
            java.srcDir(File(pocketDir, "src/packages/deeplink/java"))
            // Pocket UI copies through it.
            java.srcDir(File(pocketDir, "src/packages/clipboard/java"))
        }
    }

    packaging {
        // Prevent stripping of the Rust library — cargo already strips in
        // release mode and stripping again can break backtraces.
        jniLibs {
            // cargo-ndk also copies the cdylib of gpui-pocket, which nothing loads.
            excludes += "**/libgpui_pocket.so"
            keepDebugSymbols += listOf(
                "*/arm64-v8a/libgpui_pocket_ui_gallery.so",
                "*/armeabi-v7a/libgpui_pocket_ui_gallery.so",
                "*/x86_64/libgpui_pocket_ui_gallery.so",
                "*/x86/libgpui_pocket_ui_gallery.so"
            )
        }
    }

    // Lint configuration — relaxed for an example project.
    lint {
        abortOnError = false
        checkReleaseBuilds = false
    }
}

dependencies {
    // AndroidX SplashScreen compat (used by GpuiActivity to hold splash until native init)
    implementation("androidx.core:core-splashscreen:1.0.1")
}
