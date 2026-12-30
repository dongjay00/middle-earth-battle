plugins { id("com.android.application") }

android {
    namespace = "com.dongjay.meb"
    compileSdk = 36
    defaultConfig {
        // installs beside the released 1.x app, so the two can be compared on one phone
        applicationId = "com.dongjay.middleearthbattle.spike"
        minSdk = 29
        targetSdk = 36
        versionCode = 1
        versionName = "2.0.0-alpha.0"
        ndk { abiFilters += "arm64-v8a" }
    }
    buildTypes { release { signingConfig = signingConfigs.getByName("debug") } }
}
