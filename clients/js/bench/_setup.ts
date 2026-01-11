/* eslint-disable import/no-extraneous-dependencies */
import { createUmi as basecreateUmi } from '@trezoaplex-foundation/umi-bundle-tests';
import {
  tplProjectName,
} from '../src';

export const createUmi = async () => (await basecreateUmi()).use(tplProjectName());
