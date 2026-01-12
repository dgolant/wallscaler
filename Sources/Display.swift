import Foundation
import CoreGraphics

struct Display {
    let width: Int
    let height: Int

    var aspectRatio: String {
        let gcdValue = gcd(width, height)
        let w = width / gcdValue
        let h = height / gcdValue
        return "\(w)x\(h)"
    }

    var standardAspectRatio: String {
        let ratio = Double(width) / Double(height)

        let standardRatios: [(Double, String)] = [
            (4.0 / 3.0, "4x3"),
            (16.0 / 10.0, "16x10"),
            (16.0 / 9.0, "16x9"),
            (21.0 / 9.0, "21x9"),
            (32.0 / 9.0, "32x9"),
        ]

        var closestRatio = standardRatios[0]
        var minDiff = abs(ratio - closestRatio.0)

        for standard in standardRatios {
            let diff = abs(ratio - standard.0)
            if diff < minDiff {
                minDiff = diff
                closestRatio = standard
            }
        }

        return closestRatio.1
    }

    private func gcd(_ a: Int, _ b: Int) -> Int {
        var a = a
        var b = b
        while b != 0 {
            let temp = b
            b = a % b
            a = temp
        }
        return a
    }

    static func getPrimaryDisplay() -> Display? {
        guard let mainDisplay = CGMainDisplayID() as CGDirectDisplayID? else {
            return nil
        }

        let width = CGDisplayPixelsWide(mainDisplay)
        let height = CGDisplayPixelsHigh(mainDisplay)

        guard width > 0 && height > 0 else {
            return nil
        }

        return Display(width: width, height: height)
    }
}
