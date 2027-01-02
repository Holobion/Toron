/**
 * Says whether the browser is built on WebKitGTK, the web engine of the Linux application.
 * @param {string} userAgent the `navigator.userAgent` of the browser
 * @returns {boolean}
 */
export function isWebKitGtk(userAgent) {
  return /Linux/.test(userAgent) && /AppleWebKit/.test(userAgent) && !/Chrom|Android/.test(userAgent);
}
