import java.util.Properties

plugins { id("com.android.application") }

// Without properties: a trial that installs beside the released 1.x app, so the two can be compared on one phone.
// -Prelease: the real one, which updates 1.x and is signed with the same key (kept outside the repository).
// -Prelease=unsigned-key: the real id with the debug key, for trying the update on an emulator.
val release = findProperty("release") as String?
val keyFile = file(System.getProperty("user.home") + "/.config/middle-earth-battle/keystore.properties")

android {
    namespace = "com.dongjay.meb"
    compileSdk = 36
    defaultConfig {
        applicationId = if (release != null) "com.dongjay.middleearthbattle" else "com.dongjay.middleearthbattle.trial"
        minSdk = 29
        targetSdk = 36
        // 2.1.3 → 20103; 1.0.7 was 8
        versionName = Regex("version = \"(.+)\"").find(file("../../../Cargo.toml").readText())!!.groupValues[1]
        versionCode = (findProperty("code") as String?)?.toInt() ?: versionName!!.substringBefore('-').split('.').fold(0) { n, x -> n * 100 + x.toInt() }
        manifestPlaceholders["label"] = if (release != null) "가운데땅 전투" else "가운데땅 2.0 시험"
        ndk { abiFilters += "arm64-v8a" }
    }
    sourceSets["main"].assets.srcDir("../../mobile/assets/sfx")
    if (release == "") signingConfigs.create("release") {
        val k = Properties().apply { keyFile.inputStream().use(::load) }
        storeFile = keyFile.resolveSibling(k.getProperty("storeFile"))
        storePassword = k.getProperty("password")
        keyAlias = k.getProperty("alias")
        keyPassword = k.getProperty("password")
    }
    buildTypes { getByName("release") { signingConfig = signingConfigs.getByName(if (release == "") "release" else "debug") } }
}
