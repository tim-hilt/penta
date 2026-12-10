import Foundation
import Testing

@testable import penta

/// Which credentials a launch gets. Only a real launch may touch the Keychain:
/// elsewhere it prompts for access after every rebuild of a Debug build.
@Suite struct CloudCredentialsTests {
    @Test func aRealLaunchKeepsSecretsInTheKeychain() {
        let credentials = CloudCredentials.forLaunch(arguments: ["penta"], environment: [:])

        #expect((credentials.secrets as? KeychainSecrets)?.service == "com.timhilt.penta.cloud")
    }

    @Test func uiTestsAndScreenshotsKeepSecretsInMemory() {
        let credentials = CloudCredentials.forLaunch(arguments: ["penta", "-UITestingOpenSettings"], environment: [:])

        #expect(credentials.secrets is MemorySecrets)
        #expect(credentials.load() == nil)
    }

    @Test func hostingUnitTestsKeepsSecretsInMemory() {
        let credentials = CloudCredentials.forLaunch(
            arguments: ["penta"], environment: ["XCTestConfigurationFilePath": "/tmp/x.xctestconfiguration"])

        #expect(credentials.secrets is MemorySecrets)
    }

    @Test func memorySecretsAreReplacedAndDeleted() {
        let secrets = MemorySecrets()

        #expect(secrets.write("a", as: "token"))
        #expect(secrets.write("b", as: "token"))
        #expect(secrets.read("token") == "b")
        secrets.delete("token")
        #expect(secrets.read("token") == nil)
    }

    @Test func theCLIHostRoundTripsTheAccountThroughTheAppsCredentials() {
        let credentials = CloudCredentials(defaults: .isolated(), secrets: MemorySecrets())
        let host = AppCliHost(credentials: credentials)
        let account = CliAccount(url: "https://dav.example.com", user: "me", password: "pw")

        #expect(host.loadAccount() == nil)
        #expect(host.saveAccount(account: account))
        #expect(credentials.load() == WebDAVAccount(url: account.url, username: "me", password: "pw"))
        #expect(host.loadAccount() == account)
        host.clearAccount()
        #expect(credentials.load() == nil)
    }
}
