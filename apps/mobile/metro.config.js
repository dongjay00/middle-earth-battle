// Learn more https://docs.expo.io/guides/customizing-metro
// Expo's Metro config detects the npm workspace (apps/*, packages/*) on its own: @meb/core resolves like any package.
const { getDefaultConfig } = require('expo/metro-config');

/** @type {import('expo/metro-config').MetroConfig} */
const config = getDefaultConfig(__dirname);

module.exports = config;
