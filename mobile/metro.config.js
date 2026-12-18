// Learn more https://docs.expo.io/guides/customizing-metro
const path = require('path');
const { getDefaultConfig } = require('expo/metro-config');

/** @type {import('expo/metro-config').MetroConfig} */
const config = getDefaultConfig(__dirname);

// The game rules (engine, AI, story) live in the web project at ../src and are shared, not copied:
// one source of truth, covered by the web project's 329 rule tests.
const shared = path.resolve(__dirname, '../src');
config.watchFolders = [shared];
// shared files must resolve packages from this app's node_modules, never the web app's
config.resolver.nodeModulesPaths = [path.resolve(__dirname, 'node_modules')];
config.resolver.disableHierarchicalLookup = true;

module.exports = config;
