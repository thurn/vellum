// Checks Vellum's AltStore feed for a newer iOS release when AltStore Classic or SideStore
// is installed on the device, and builds the deep link that installs it.

import UIKit

enum AltStoreUpdate {
    private static let feedURL = URL(string: "https://releases.playvellum.com/altstore.json")!
    private static let allowedHost = "releases.playvellum.com"
    private static let bundleIdentifier = "com.playvellum"
    private static let schemes = ["altstore-classic", "sidestore"]

    private struct Feed: Decodable {
        let apps: [App]
    }

    private struct App: Decodable {
        let bundleIdentifier: String
        let versions: [Version]
    }

    private struct Version: Decodable {
        let buildVersion: String
        let downloadURL: String
        let minOSVersion: String?
    }

    /// Returns the URL scheme of an installed sideloading store (`altstore-classic` or
    /// `sidestore`), or `nil` when neither is installed. Must be called on the main thread.
    static func installedScheme() -> String? {
        for scheme in schemes {
            if let probe = URL(string: "\(scheme)://"), UIApplication.shared.canOpenURL(probe) {
                return scheme
            }
        }
        return nil
    }

    /// Checks `altstore.json` when AltStore Classic or SideStore is installed and calls
    /// `completion` on the main thread with an install URL if a newer compatible build exists,
    /// or `nil` if the running build is already up to date. Network and parse failures are
    /// ignored so the current state stays unchanged.
    static func check(currentSerial: UInt64, completion: @escaping (String?) -> Void) {
        guard currentSerial > 0, let scheme = installedScheme() else { return }
        let systemVersion = UIDevice.current.systemVersion
        var request = URLRequest(url: feedURL, cachePolicy: .reloadIgnoringLocalCacheData)
        request.timeoutInterval = 15
        URLSession.shared.dataTask(with: request) { data, response, error in
            guard error == nil,
                let http = response as? HTTPURLResponse,
                (200..<300).contains(http.statusCode),
                let data,
                let feed = try? JSONDecoder().decode(Feed.self, from: data),
                let app = feed.apps.first(where: { $0.bundleIdentifier == bundleIdentifier }),
                let latest = app.versions.first(where: { version in
                    guard let minOS = version.minOSVersion else { return true }
                    return systemVersion.compare(minOS, options: .numeric) != .orderedAscending
                }),
                let latestSerial = UInt64(latest.buildVersion)
            else {
                return
            }
            let installURL: String?
            if latestSerial > currentSerial,
                let download = URL(string: latest.downloadURL),
                download.scheme == "https",
                download.host == allowedHost
            {
                var components = URLComponents()
                components.scheme = scheme
                components.host = "install"
                components.queryItems = [URLQueryItem(name: "url", value: latest.downloadURL)]
                installURL = components.url?.absoluteString
            } else {
                installURL = nil
            }
            DispatchQueue.main.async {
                completion(installURL)
            }
        }.resume()
    }
}
