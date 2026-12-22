import XCTest

extension XCUIElement {
    /// Whether the part `area` (in fractions of the element's size) shows more than one shade on
    /// screen, as text or a drawing does; a single fill doesn't.
    @MainActor func showsShades(in area: CGRect = CGRect(x: 0, y: 0, width: 1, height: 1)) -> Bool {
        #if os(macOS)
            let image = screenshot().image.cgImage(forProposedRect: nil, context: nil, hints: nil)
        #else
            let image = screenshot().image.cgImage
        #endif
        guard let image else { return false }
        let width = image.width
        let height = image.height
        var pixels = [UInt8](repeating: 0, count: width * height * 4)
        let drawn = pixels.withUnsafeMutableBytes { buffer in
            CGContext(
                data: buffer.baseAddress, width: width, height: height, bitsPerComponent: 8, bytesPerRow: width * 4,
                space: CGColorSpaceCreateDeviceRGB(), bitmapInfo: CGImageAlphaInfo.premultipliedLast.rawValue
            )
            .map { $0.draw(image, in: CGRect(x: 0, y: 0, width: width, height: height)) } != nil
        }
        guard drawn else { return false }
        var shades: (min: Int, max: Int) = (255, 0)
        for y in Int(area.minY * CGFloat(height))..<Int(area.maxY * CGFloat(height)) {
            for x in Int(area.minX * CGFloat(width))..<Int(area.maxX * CGFloat(width)) {
                let i = (y * width + x) * 4
                let shade = (Int(pixels[i]) + Int(pixels[i + 1]) + Int(pixels[i + 2])) / 3
                shades = (min(shades.min, shade), max(shades.max, shade))
            }
        }
        return shades.max - shades.min > 60
    }
}
