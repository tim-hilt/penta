import Foundation
import Testing

@testable import penta

/// Signing in, renewing tokens and Syncing with Google Drive and OneDrive
/// through `URLSessionSender`, against local fakes of their APIs (`LocalTransport`
/// points the providers' hosts at them). Real accounts are ticket 41's.
@Suite struct ProviderSyncTests {
    private func transport(_ fake: FakeProvider) throws -> LocalTransport {
        LocalTransport(port: fake.server.port, sender: URLSessionSender(trusting: [try TLSServer.root()]))
    }

    /// A Note file Sync accepts: front matter with an `id`.
    private func note(_ id: String) -> String {
        "---\nid: \(id)\ntitle: Test\nupdated: 2026-01-01T00:00:00Z\n---\nBody\n"
    }

    // MARK: Google Drive

    private func signInToGoogle(_ fake: FakeGoogleDrive, transport: LocalTransport) throws -> GoogleDriveAccount {
        let signIn = try GoogleDriveSignIn.start(clientId: FakeGoogleDrive.clientID, transport: transport)
        return try signIn.finish(redirect: fake.browser(signIn.url(), consent: true))
    }

    private func startGoogleSync(
        _ device: SyncDevice, _ account: GoogleDriveAccount, _ transport: LocalTransport,
        tokens: TokenObserver = RecordedTokens()
    ) throws -> CloudSync {
        try CloudSync.startGoogleDrive(
            clientId: FakeGoogleDrive.clientID, refreshToken: account.refreshToken, tokens: tokens,
            transport: transport, directories: device.directories, observer: device.events)
    }

    @Test func signingInToGoogleCreatesTheFolderAndTellsTheAccount() throws {
        let fake = try FakeGoogleDrive().start()
        let account = try signInToGoogle(fake, transport: transport(fake))

        #expect(account.email == FakeGoogleDrive.email)
        #expect(fake.heldRefreshTokens == [account.refreshToken])
        #expect(fake.files.map(\.name) == ["penta"])
    }

    @Test func refusedConsentIsAccessDenied() throws {
        let fake = try FakeGoogleDrive().start()
        let signIn = try GoogleDriveSignIn.start(clientId: FakeGoogleDrive.clientID, transport: transport(fake))

        #expect(throws: ConnectError.AccessDenied) {
            try signIn.finish(redirect: fake.browser(signIn.url(), consent: false))
        }
        #expect(fake.seen.isEmpty)
    }

    @Test func googleSyncListsUploadsDownloadsAndDeletes() throws {
        let fake = try FakeGoogleDrive().start()
        let transport = try transport(fake)
        let account = try signInToGoogle(fake, transport: transport)
        fake.add("from-cloud.md", in: "Notes", Data(note("aaaaaaaaaaaa").utf8))
        let device = try SyncDevice()
        try device.write("Notes/from-device.md", note("bbbbbbbbbbbb"))

        let sync = try startGoogleSync(device, account, transport)

        #expect(device.eventually { device.exists("Notes/from-cloud.md") })
        #expect(device.eventually { fake.content(of: "from-device.md", in: "Notes") != nil })
        #expect(device.read("Notes/from-cloud.md") == Data(note("aaaaaaaaaaaa").utf8))
        #expect(fake.content(of: "from-device.md", in: "Notes") == Data(note("bbbbbbbbbbbb").utf8))

        try device.remove("Notes/from-device.md")
        sync.localChange()
        #expect(device.eventually { fake.content(of: "from-device.md", in: "Notes") == nil })
    }

    @Test func googleRenewsAnExpiredAccessToken() throws {
        let fake = try FakeGoogleDrive().start()
        let transport = try transport(fake)
        let account = try signInToGoogle(fake, transport: transport)
        let device = try SyncDevice()
        let sync = try startGoogleSync(device, account, transport)
        #expect(device.eventually { device.events.statuses.contains(.upToDate) })

        fake.expireAccessTokens()
        try device.write("Notes/after.md", note("cccccccccccc"))
        sync.localChange()

        #expect(device.eventually { fake.content(of: "after.md", in: "Notes") != nil })
        #expect(!device.events.statuses.contains(.accessLost))
    }

    @Test func aRotatedGoogleRefreshTokenReachesTheKeychainHook() throws {
        let fake = try FakeGoogleDrive().start()
        let transport = try transport(fake)
        let account = try signInToGoogle(fake, transport: transport)
        fake.rotateRefreshTokens()
        let tokens = RecordedTokens()
        let device = try SyncDevice()

        let sync = try startGoogleSync(device, account, transport, tokens: tokens)

        #expect(device.eventually { !tokens.tokens.isEmpty })
        #expect(fake.heldRefreshTokens.contains(tokens.tokens.last!))
        #expect(!tokens.tokens.contains(account.refreshToken))
        withExtendedLifetime(sync) {}
    }

    @Test func revokedGoogleAccessLosesAccess() throws {
        let fake = try FakeGoogleDrive().start()
        let transport = try transport(fake)
        let account = try signInToGoogle(fake, transport: transport)
        fake.revoke()
        let device = try SyncDevice()

        let sync = try startGoogleSync(device, account, transport)

        #expect(device.eventually { device.events.statuses.contains(.accessLost) })
        withExtendedLifetime(sync) {}
    }

    // MARK: OneDrive

    private func signInToOneDrive(_ fake: FakeOneDrive, transport: LocalTransport) throws -> OneDriveAccount {
        let signIn = try OneDriveSignIn.start(clientId: FakeOneDrive.clientID, transport: transport)
        return try signIn.finish(redirect: fake.browser(signIn.url(), consent: true))
    }

    private func startOneDriveSync(
        _ device: SyncDevice, _ account: OneDriveAccount, _ transport: LocalTransport,
        tokens: TokenObserver = RecordedTokens()
    ) throws -> CloudSync {
        try CloudSync.startOneDrive(
            clientId: FakeOneDrive.clientID, refreshToken: account.refreshToken, tokens: tokens,
            transport: transport, directories: device.directories, observer: device.events)
    }

    @Test func signingInToOneDriveTellsTheAccount() throws {
        let fake = try FakeOneDrive().start()
        let account = try signInToOneDrive(fake, transport: transport(fake))

        #expect(account.email == FakeOneDrive.email)
        #expect(fake.heldRefreshTokens == [account.refreshToken])
    }

    @Test func oneDriveSyncListsUploadsDownloadsAndDeletes() throws {
        let fake = try FakeOneDrive().start()
        let transport = try transport(fake)
        let account = try signInToOneDrive(fake, transport: transport)
        fake.add("Notes/from-cloud.md", Data(note("aaaaaaaaaaaa").utf8))
        let device = try SyncDevice()
        try device.write("Notes/from-device.md", note("bbbbbbbbbbbb"))

        let sync = try startOneDriveSync(device, account, transport)

        #expect(device.eventually { device.exists("Notes/from-cloud.md") })
        #expect(device.eventually { fake.content(of: "Notes/from-device.md") != nil })
        #expect(device.read("Notes/from-cloud.md") == Data(note("aaaaaaaaaaaa").utf8))

        try device.remove("Notes/from-device.md")
        sync.localChange()
        #expect(device.eventually { fake.content(of: "Notes/from-device.md") == nil })
    }

    @Test func aRedirectedDownloadIsAskedWithoutTheToken() throws {
        let fake = try FakeOneDrive().start()
        let transport = try transport(fake)
        let account = try signInToOneDrive(fake, transport: transport)
        fake.add("Notes/from-cloud.md", Data(note("aaaaaaaaaaaa").utf8))
        let device = try SyncDevice()

        let sync = try startOneDriveSync(device, account, transport)

        #expect(device.eventually { device.exists("Notes/from-cloud.md") })
        #expect(fake.seen.contains { $0.path.hasPrefix("/download/") })
        #expect(!fake.sentTokenToHandedOutURL)
        withExtendedLifetime(sync) {}
    }

    @Test func aBigBlobUploadsInPartsWithoutTheToken() throws {
        let fake = try FakeOneDrive().start()
        let transport = try transport(fake)
        let account = try signInToOneDrive(fake, transport: transport)
        let device = try SyncDevice()
        let book = Data((0..<(12 << 20)).map { UInt8(truncatingIfNeeded: $0 &* 31) })
        try device.write("Books/large.epub", book)

        let sync = try startOneDriveSync(device, account, transport)

        #expect(device.eventually { fake.content(of: "Books/large.epub") == book })
        #expect(fake.seen.filter { $0.path.hasPrefix("/session/") }.count == 2)
        #expect(!fake.sentTokenToHandedOutURL)
        withExtendedLifetime(sync) {}
    }

    @Test func oneDriveRenewsAnExpiredAccessToken() throws {
        let fake = try FakeOneDrive().start()
        let transport = try transport(fake)
        let account = try signInToOneDrive(fake, transport: transport)
        let device = try SyncDevice()
        let sync = try startOneDriveSync(device, account, transport)
        #expect(device.eventually { device.events.statuses.contains(.upToDate) })

        fake.expireAccessTokens()
        try device.write("Notes/after.md", note("cccccccccccc"))
        sync.localChange()

        #expect(device.eventually { fake.content(of: "Notes/after.md") != nil })
        #expect(!device.events.statuses.contains(.accessLost))
    }

    @Test func aRotatedOneDriveRefreshTokenReachesTheKeychainHook() throws {
        let fake = try FakeOneDrive().start()
        let transport = try transport(fake)
        let account = try signInToOneDrive(fake, transport: transport)
        fake.rotateRefreshTokens()
        let tokens = RecordedTokens()
        let device = try SyncDevice()

        let sync = try startOneDriveSync(device, account, transport, tokens: tokens)

        #expect(device.eventually { !tokens.tokens.isEmpty })
        #expect(fake.heldRefreshTokens.contains(tokens.tokens.last!))
        withExtendedLifetime(sync) {}
    }
}
