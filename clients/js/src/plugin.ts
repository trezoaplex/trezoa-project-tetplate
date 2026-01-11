import { UmiPlugin } from '@trezoaplex-foundation/umi';
import { createMplProjectNameProgram } from './generated';

export const tplProjectName = (): UmiPlugin => ({
  install(umi) {
    umi.programs.add(createMplProjectNameProgram(), false);
  },
});
