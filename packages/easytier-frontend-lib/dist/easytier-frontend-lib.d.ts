import { App } from 'vue';
import { Config, Status, ConfigEditDialog, RemoteManagement, UrlListInput } from './components';
import { default as I18nUtils } from './modules/i18n';
import * as NetworkTypes from './types/network';
import * as Api from './modules/api';
import * as Utils from './modules/utils';
export interface FrontendLibOptions {
    skipPrimeVue?: boolean;
}
declare const EasytierFrontendLib: {
    install: (app: App, options?: FrontendLibOptions) => void;
};
export default EasytierFrontendLib;
export { Config, ConfigEditDialog, RemoteManagement, Status, UrlListInput, I18nUtils, NetworkTypes, Api, Utils };
