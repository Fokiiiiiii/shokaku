plugins {
    id("com.android.application")
}

android {
    namespace = "sh.foki.shokaku"
    compileSdk = 35

    defaultConfig {
        applicationId = "sh.foki.shokaku"
        minSdk = 29
        targetSdk = 35
        versionCode = 1
        versionName = "0.1.0"
        ndk {
            abiFilters += if (project.hasProperty("emulator")) listOf("arm64-v8a", "x86_64") else listOf("arm64-v8a")
        }
        buildConfigField("String", "UPDATE_REPOSITORY", "\"${providers.gradleProperty("updateRepository").get()}\"")
    }
    ndkVersion = "27.2.12479018"
    buildFeatures {
        buildConfig = true
    }
    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }
    packaging {
        jniLibs {
            useLegacyPackaging = true
            keepDebugSymbols += setOf("**/libshokaku_server.so", "**/libshokaku_android.so")
        }
    }
    androidResources {
        noCompress += "zip"
    }
}

val paletteClasses = layout.buildDirectory.dir("palette-contrast")
val compilePaletteContrast = tasks.register<JavaCompile>("compilePaletteContrast") {
    source(file("src/test/java/PaletteContrast.java"), file("src/main/java/sh/foki/shokaku/Palette.java"))
    classpath = files()
    destinationDirectory.set(paletteClasses)
    options.release.set(17)
}

tasks.register<JavaExec>("paletteContrast") {
    dependsOn(compilePaletteContrast)
    classpath(paletteClasses)
    mainClass.set("sh.foki.shokaku.PaletteContrast")
}

val updateCheckClasses = layout.buildDirectory.dir("update-checks")
val compileUpdateChecks = tasks.register<JavaCompile>("compileUpdateChecks") {
    source(file("src/test/java/UpdateCheckerChecks.java"), file("src/main/java/sh/foki/shokaku/UpdateChecker.java"))
    classpath = files()
    destinationDirectory.set(updateCheckClasses)
    options.release.set(17)
}

tasks.register<JavaExec>("updateChecks") {
    dependsOn(compileUpdateChecks)
    classpath(updateCheckClasses)
    mainClass.set("sh.foki.shokaku.UpdateCheckerChecks")
}
