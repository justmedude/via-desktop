import { builtinModules } from 'node:module';
import { defineConfig, mergeConfig } from 'vite';
import base from '../vite.config';
export default mergeConfig(base, defineConfig({
  publicDir: false,
  build: {
    outDir: '.vite/build',
    emptyOutDir: true,
    target: 'node22',
    lib: { entry: {main:'src/main.ts',server:'src/server.ts'}, formats:['cjs'] },
    rollupOptions: {
      external: ['electron', ...builtinModules, ...builtinModules.map(m=>`node:${m}`)],
      output: { format:'cjs', entryFileNames:'[name].js',chunkFileNames:'[name]-[hash].js' }
    }
  }
}));
