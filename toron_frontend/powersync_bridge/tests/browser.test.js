import assert from 'node:assert/strict';
import { test } from 'node:test';
import { isWebKitGtk } from '../src/browser.js';

const LINUX = 'Mozilla/5.0 (X11; Linux x86_64)';
const WEBKIT = 'AppleWebKit/605.1.15 (KHTML, like Gecko)';

test('recognises the web engine of the Linux application only', () => {
  assert.equal(isWebKitGtk(`${LINUX} ${WEBKIT} Version/26.0 Safari/605.1.15`), true);
  for (const userAgent of [
    `${LINUX} AppleWebKit/537.36 (KHTML, like Gecko) Chrome/143.0.0.0 Safari/537.36`,
    'Mozilla/5.0 (Linux; Android 10; K) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/143.0.0.0 Mobile Safari/537.36',
    'Mozilla/5.0 (X11; Linux x86_64; rv:146.0) Gecko/20100101 Firefox/146.0',
    `Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) ${WEBKIT} Version/26.0 Safari/605.1.15`,
  ]) {
    assert.equal(isWebKitGtk(userAgent), false, userAgent);
  }
});
