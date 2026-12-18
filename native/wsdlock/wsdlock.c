#include <android/binder_ibinder.h>
#include <android/binder_parcel.h>
#include <android/binder_status.h>
#include <dlfcn.h>
#include <signal.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/system_properties.h>
#include <unistd.h>

#define LOCK_TAG "android-smb-server-wsd"
#define OP_PACKAGE "android"

typedef AIBinder* (*get_service_fn)(const char*);

static binder_status_t unsupported_on_transact(AIBinder* binder, transaction_code_t code,
                                               const AParcel* in, AParcel* out) {
    (void)binder;
    (void)code;
    (void)in;
    (void)out;
    return STATUS_UNKNOWN_TRANSACTION;
}

static void* class_on_create(void* args) {
    return args;
}

static void class_on_destroy(void* userData) {
    (void)userData;
}

static AIBinder* get_service(const char* name) {
    get_service_fn fn = (get_service_fn)dlsym(RTLD_DEFAULT, "AServiceManager_getService");
    if (fn == NULL) {
        const char* error = dlerror();
        fprintf(stderr, "ERROR: AServiceManager_getService unavailable: %s\n",
                error != NULL ? error : "unknown");
        return NULL;
    }
    return fn(name);
}

static int acquire_code_for_api(int api, int* four_args) {
    *four_args = 0;
    switch (api) {
        case 29: return 39;
        case 30: return 44;
        case 31:
        case 32: return 50;
        case 33: return 58;
        case 34: return 65;
        case 35: return 66;
        case 36:
        case 37:
            *four_args = 1;
            return 67;
        default:
            return -1;
    }
}

static int write_string_field(AParcel* parcel, const char* value) {
    if (value == NULL) {
        return AParcel_writeString(parcel, NULL, -1) == STATUS_OK ? 0 : -1;
    }
    return AParcel_writeString(parcel, value, (int32_t)strlen(value)) == STATUS_OK ? 0 : -1;
}

int main(void) {
    setbuf(stdout, NULL);
    setbuf(stderr, NULL);
    signal(SIGHUP, SIG_IGN);

    char sdk_text[PROP_VALUE_MAX] = {0};
    __system_property_get("ro.build.version.sdk", sdk_text);
    int api = atoi(sdk_text);
    int four_args = 0;
    int code = acquire_code_for_api(api, &four_args);
    if (code < 0) {
        fprintf(stderr, "ERROR: unsupported_sdk=%d\n", api);
        return 2;
    }

    AIBinder_Class* token_class = AIBinder_Class_define(
        "android_smb_server.multicast.lock.token", class_on_create, class_on_destroy,
        unsupported_on_transact);
    AIBinder_Class* wifi_class = AIBinder_Class_define(
        "android.net.wifi.IWifiManager", class_on_create, class_on_destroy,
        unsupported_on_transact);
    if (token_class == NULL || wifi_class == NULL) {
        fprintf(stderr, "ERROR: failed to define binder classes\n");
        return 3;
    }

    AIBinder* token = AIBinder_new(token_class, NULL);
    if (token == NULL) {
        fprintf(stderr, "ERROR: failed to create lock token\n");
        return 4;
    }

    AIBinder* wifi = get_service("wifi");
    if (wifi == NULL) {
        fprintf(stderr, "ERROR: wifi service unavailable\n");
        return 5;
    }
    if (!AIBinder_associateClass(wifi, wifi_class)) {
        fprintf(stderr, "ERROR: failed to associate IWifiManager class\n");
        return 6;
    }

    AParcel* in = NULL;
    binder_status_t status = AIBinder_prepareTransaction(wifi, &in);
    if (status != STATUS_OK || in == NULL) {
        fprintf(stderr, "ERROR: prepareTransaction status=%d\n", (int)status);
        return 7;
    }

    if (AParcel_writeStrongBinder(in, token) != STATUS_OK ||
        write_string_field(in, LOCK_TAG) != 0 ||
        (four_args && (write_string_field(in, NULL) != 0 ||
                       write_string_field(in, OP_PACKAGE) != 0))) {
        fprintf(stderr, "ERROR: failed to write acquireMulticastLock arguments\n");
        AParcel_delete(in);
        return 8;
    }

    AParcel* out = NULL;
    status = AIBinder_transact(wifi, (transaction_code_t)code, &in, &out, 0);
    if (status != STATUS_OK) {
        fprintf(stderr, "ERROR: transact status=%d code=%d api=%d\n", (int)status, code, api);
        if (out != NULL) AParcel_delete(out);
        return 9;
    }

    if (out != NULL) {
        AStatus* lock_status = NULL;
        binder_status_t read_status = AParcel_readStatusHeader(out, &lock_status);
        if (read_status == STATUS_OK && lock_status != NULL) {
            if (!AStatus_isOk(lock_status)) {
                fprintf(stderr, "ERROR: service status=%d message=%s\n",
                        (int)AStatus_getExceptionCode(lock_status),
                        AStatus_getMessage(lock_status) != NULL
                            ? AStatus_getMessage(lock_status) : "");
                AStatus_delete(lock_status);
                AParcel_delete(out);
                return 10;
            }
            AStatus_delete(lock_status);
        } else {
            fprintf(stderr, "WARN: status header read failed status=%d\n", (int)read_status);
        }
        AParcel_delete(out);
    }

    printf("SMB_WSD_LOCK_ACQUIRED mode=native api=%d code=%d args=%d uid=%d\n",
           api, code, four_args ? 4 : 2, (int)getuid());
    for (;;) {
        pause();
    }
}
