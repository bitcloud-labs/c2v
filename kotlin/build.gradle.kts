plugins {
    kotlin("jvm") version "2.1.0"
}

group = "io.bitcloud.c2v"
version = "1.0.0-alpha.0"

repositories { mavenCentral() }

dependencies {
    implementation("org.json:json:20240303")
    testImplementation(kotlin("test"))
}

tasks.test { useJUnitPlatform() }
kotlin { jvmToolchain(21) }
