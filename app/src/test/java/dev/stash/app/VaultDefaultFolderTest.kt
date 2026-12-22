package dev.stash.app

import org.junit.Assert.assertEquals
import org.junit.Test

class VaultDefaultFolderTest {
    @Test fun defaultsToLowercaseStashForNewInstalls() {
        assertEquals("stash", Vault.resolveDefaultFolder("Download", emptySequence()))
        assertEquals("stash", Vault.resolveDefaultFolder("Download", sequenceOf("Download/Other/file.mp4")))
    }

    @Test fun keepsExistingLegacyStashFolder() {
        assertEquals("Stash", Vault.resolveDefaultFolder("Download", sequenceOf("Download/Stash/video.mp4")))
        assertEquals("stash", Vault.resolveDefaultFolder("Download", sequenceOf("Download/stash/video.mp4")))
    }
}
