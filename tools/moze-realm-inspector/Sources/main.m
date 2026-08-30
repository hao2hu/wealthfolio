#import <Foundation/Foundation.h>
#import <Realm/Realm.h>

#import "RLMObjectStore.h"
#import "RLMRealmConfiguration_Private.h"
#import "NeutralExport.h"

static NSArray<NSString *> *ExcludedTypeFragments(void) {
    return @[
        @"appconfig",
        @"backup",
        @"cloud",
        @"device",
        @"package",
        @"preference",
        @"token",
    ];
}

static NSString *PropertyTypeName(RLMPropertyType type) {
    switch (type) {
        case RLMPropertyTypeInt: return @"int";
        case RLMPropertyTypeBool: return @"bool";
        case RLMPropertyTypeFloat: return @"float";
        case RLMPropertyTypeDouble: return @"double";
        case RLMPropertyTypeString: return @"string";
        case RLMPropertyTypeData: return @"data";
        case RLMPropertyTypeDate: return @"date";
        case RLMPropertyTypeObject: return @"object";
        case RLMPropertyTypeLinkingObjects: return @"linkingObjects";
        case RLMPropertyTypeAny: return @"any";
        case RLMPropertyTypeObjectId: return @"objectId";
        case RLMPropertyTypeDecimal128: return @"decimal128";
        case RLMPropertyTypeUUID: return @"uuid";
    }
}

static void Fail(NSString *message) {
    fprintf(stderr, "Error: %s\n", message.UTF8String);
    exit(1);
}

int main(int argc, const char *argv[]) {
    @autoreleasepool {
        BOOL includeSchema = NO;
        BOOL includeMozeUsage = NO;
        NSString *neutralOutputPath = nil;
        NSUInteger neutralSeedLimit = 20;
        NSString *sourcePath = nil;

        for (int index = 1; index < argc; index++) {
            NSString *argument = [NSString stringWithUTF8String:argv[index]];
            if ([argument isEqualToString:@"--schema"]) {
                includeSchema = YES;
            } else if ([argument isEqualToString:@"--moze-usage"]) {
                includeMozeUsage = YES;
            } else if ([argument isEqualToString:@"--extract-neutral"]) {
                if (++index >= argc) Fail(@"--extract-neutral requires an output path");
                neutralOutputPath = [NSString stringWithUTF8String:argv[index]];
            } else if ([argument isEqualToString:@"--limit"]) {
                if (++index >= argc) Fail(@"--limit requires a positive integer");
                NSInteger parsed = [[NSString stringWithUTF8String:argv[index]] integerValue];
                if (parsed <= 0) Fail(@"--limit requires a positive integer");
                neutralSeedLimit = (NSUInteger)parsed;
            } else if ([argument hasPrefix:@"--"] || sourcePath != nil) {
                Fail(@"usage: moze-realm-inspector [--schema] [--moze-usage] [--extract-neutral FILE --limit N] /path/to/moze.realm");
            } else {
                sourcePath = argument;
            }
        }

        if (sourcePath == nil) {
            Fail(@"usage: moze-realm-inspector [--schema] [--moze-usage] [--extract-neutral FILE --limit N] /path/to/moze.realm");
        }

        NSURL *sourceURL = [NSURL fileURLWithPath:sourcePath].URLByStandardizingPath;
        NSFileManager *fileManager = NSFileManager.defaultManager;
        if (![fileManager fileExistsAtPath:sourceURL.path]) {
            Fail([NSString stringWithFormat:@"Realm file does not exist: %@", sourceURL.path]);
        }

        NSURL *temporaryRoot = [[NSURL fileURLWithPath:NSTemporaryDirectory() isDirectory:YES]
            URLByAppendingPathComponent:[NSString stringWithFormat:@"moze-realm-inspector-%@", NSUUID.UUID.UUIDString]
            isDirectory:YES];
        NSURL *workingURL = [temporaryRoot URLByAppendingPathComponent:@"inspection.realm"];
        NSError *error = nil;

        if (![fileManager createDirectoryAtURL:temporaryRoot
                   withIntermediateDirectories:YES
                                    attributes:nil
                                         error:&error]) {
            Fail(error.localizedDescription);
        }

        // Realm may upgrade an old file format while opening it. Work only on
        // a temporary copy so the supplied backup is never changed.
        if (![fileManager copyItemAtURL:sourceURL toURL:workingURL error:&error]) {
            Fail(error.localizedDescription);
        }

        @try {
            RLMRealmConfiguration *configuration = RLMRealmConfiguration.defaultConfiguration;
            configuration.fileURL = workingURL;
            configuration.dynamic = YES;
            RLMRealm *realm = [RLMRealm realmWithConfiguration:configuration error:&error];
            if (realm == nil) {
                Fail(error.localizedDescription);
            }

            NSArray<RLMObjectSchema *> *schemas = [realm.schema.objectSchema
                sortedArrayUsingComparator:^NSComparisonResult(RLMObjectSchema *left, RLMObjectSchema *right) {
                    return [left.className compare:right.className];
                }];
            NSMutableArray<NSDictionary *> *types = NSMutableArray.array;
            NSMutableArray<NSString *> *excludedTypes = NSMutableArray.array;

            for (RLMObjectSchema *schema in schemas) {
                NSString *lowered = schema.className.lowercaseString;
                BOOL excluded = NO;
                for (NSString *fragment in ExcludedTypeFragments()) {
                    if ([lowered containsString:fragment]) {
                        excluded = YES;
                        break;
                    }
                }
                if (excluded) {
                    [excludedTypes addObject:schema.className];
                    continue;
                }

                NSUInteger activeCount = RLMGetObjects(realm, schema.className, nil).count;
                if (schema[@"isDeleted"] != nil) {
                    activeCount = RLMGetObjects(
                        realm,
                        schema.className,
                        [NSPredicate predicateWithFormat:@"isDeleted == NO"]
                    ).count;
                }

                NSMutableDictionary *summary = [@{
                    @"name": schema.className,
                    @"count": @(RLMGetObjects(realm, schema.className, nil).count),
                    @"activeCount": @(activeCount),
                    @"embedded": @(schema.isEmbedded),
                    @"primaryKey": schema.primaryKeyProperty.name ?: NSNull.null,
                } mutableCopy];

                if (includeSchema) {
                    NSMutableArray<NSDictionary *> *properties = NSMutableArray.array;
                    for (RLMProperty *property in schema.properties) {
                        NSString *collection = nil;
                        if (property.array) collection = @"array";
                        else if (property.set) collection = @"set";
                        else if (property.dictionary) collection = @"dictionary";

                        [properties addObject:@{
                            @"name": property.name,
                            @"type": PropertyTypeName(property.type),
                            @"objectType": property.objectClassName ?: NSNull.null,
                            @"optional": @(property.optional),
                            @"collection": collection ?: NSNull.null,
                        }];
                    }
                    summary[@"properties"] = properties;
                }
                [types addObject:summary];
            }

            NSDictionary *attributes = [fileManager attributesOfItemAtPath:sourceURL.path error:&error];
            if (attributes == nil) {
                Fail(error.localizedDescription);
            }

            NSMutableDictionary *result = [@{
                @"source": sourceURL.path,
                @"sourceBytes": attributes[NSFileSize] ?: @0,
                @"types": types,
                @"excludedTypes": excludedTypes,
            } mutableCopy];

            if (neutralOutputPath != nil) {
                NSURL *outputURL = [NSURL fileURLWithPath:neutralOutputPath].URLByStandardizingPath;
                if ([fileManager fileExistsAtPath:outputURL.path]) {
                    Fail([NSString stringWithFormat:@"Neutral output already exists: %@", outputURL.path]);
                }
                NSDictionary *bundle = BuildNeutralBundle(realm, neutralSeedLimit);
                NSData *bundleJSON = [NSJSONSerialization dataWithJSONObject:bundle
                                                                       options:NSJSONWritingPrettyPrinted | NSJSONWritingSortedKeys
                                                                         error:&error];
                if (bundleJSON == nil || ![bundleJSON writeToURL:outputURL options:NSDataWritingAtomic error:&error]) {
                    Fail(error.localizedDescription);
                }
                result[@"neutralExtraction"] = @{
                    @"output": outputURL.path,
                    @"version": bundle[@"version"],
                    @"selection": bundle[@"selection"],
                };
            }

            if (includeMozeUsage) {
                NSMutableDictionary *eventTypes = NSMutableDictionary.dictionary;
                NSMutableDictionary *eventDefinitionTypes = NSMutableDictionary.dictionary;
                NSMutableDictionary *happenTypes = NSMutableDictionary.dictionary;
                NSMutableDictionary *recordTypes = NSMutableDictionary.dictionary;
                for (NSInteger value = 0; value <= 8; value++) {
                    NSPredicate *activeEventType = [NSPredicate predicateWithFormat:
                        @"isDeleted == NO AND eventType == %ld", (long)value];
                    NSPredicate *activeHappenType = [NSPredicate predicateWithFormat:
                        @"isDeleted == NO AND happenType == %ld", (long)value];
                    NSUInteger eventTypeCount = RLMGetObjects(realm, @"AHRecord", activeEventType).count;
                    NSUInteger eventDefinitionTypeCount = RLMGetObjects(
                        realm,
                        @"AHRecord",
                        [NSPredicate predicateWithFormat:
                            @"isDeleted == NO AND isEvent == YES AND eventType == %ld", (long)value]
                    ).count;
                    NSUInteger happenTypeCount = RLMGetObjects(realm, @"AHRecord", activeHappenType).count;
                    if (eventTypeCount > 0) eventTypes[[NSString stringWithFormat:@"%ld", (long)value]] = @(eventTypeCount);
                    if (eventDefinitionTypeCount > 0) {
                        eventDefinitionTypes[[NSString stringWithFormat:@"%ld", (long)value]] = @(eventDefinitionTypeCount);
                    }
                    if (happenTypeCount > 0) happenTypes[[NSString stringWithFormat:@"%ld", (long)value]] = @(happenTypeCount);
                }
                for (NSInteger value = 0; value <= 32; value++) {
                    NSUInteger recordTypeCount = RLMGetObjects(
                        realm,
                        @"AHRecord",
                        [NSPredicate predicateWithFormat:
                            @"isDeleted == NO AND type == %ld", (long)value]
                    ).count;
                    if (recordTypeCount > 0) {
                        recordTypes[[NSString stringWithFormat:@"%ld", (long)value]] = @(recordTypeCount);
                    }
                }

                RLMResults *activeRecords = RLMGetObjects(
                    realm,
                    @"AHRecord",
                    [NSPredicate predicateWithFormat:@"isDeleted == NO"]
                );
                NSMutableSet<NSString *> *recordIdentifiers = NSMutableSet.set;
                for (id record in activeRecords) {
                    NSString *identifier = [record valueForKey:@"identifier"];
                    if (identifier.length > 0) [recordIdentifiers addObject:identifier];
                }

                NSMutableDictionary<NSString *, NSNumber *> *relatedGroupSizes = NSMutableDictionary.dictionary;
                NSUInteger relatedRecordCount = 0;
                NSUInteger relatedIdsMatchingRecords = 0;
                for (id record in activeRecords) {
                    NSString *relatedID = [record valueForKey:@"relatedID"];
                    if (relatedID.length == 0) continue;
                    relatedRecordCount++;
                    if ([recordIdentifiers containsObject:relatedID]) relatedIdsMatchingRecords++;
                    relatedGroupSizes[relatedID] = @([relatedGroupSizes[relatedID] unsignedIntegerValue] + 1);
                }
                NSMutableDictionary<NSString *, NSNumber *> *relatedGroupSizeDistribution = NSMutableDictionary.dictionary;
                NSUInteger largestRelatedGroup = 0;
                for (NSNumber *sizeValue in relatedGroupSizes.allValues) {
                    NSUInteger size = sizeValue.unsignedIntegerValue;
                    largestRelatedGroup = MAX(largestRelatedGroup, size);
                    NSString *key = [NSString stringWithFormat:@"%lu", (unsigned long)size];
                    relatedGroupSizeDistribution[key] = @([relatedGroupSizeDistribution[key] unsignedIntegerValue] + 1);
                }

                NSDictionary *recordRelationships = @{
                    @"relatedRecordCount": @(relatedRecordCount),
                    @"relatedGroupCount": @(relatedGroupSizes.count),
                    @"relatedIdsMatchingRecordIdentifiers": @(relatedIdsMatchingRecords),
                    @"largestRelatedGroup": @(largestRelatedGroup),
                    @"relatedGroupSizeDistribution": relatedGroupSizeDistribution,
                    @"transferLinkedRecordCount": @(
                        RLMGetObjects(realm, @"AHRecord",
                            [NSPredicate predicateWithFormat:@"isDeleted == NO AND transferID != nil AND transferID != ''"]).count
                    ),
                    @"refundLinkedRecordCount": @(
                        RLMGetObjects(realm, @"AHRecord",
                            [NSPredicate predicateWithFormat:@"isDeleted == NO AND refundID != nil AND refundID != ''"]).count
                    ),
                    @"feeLinkedRecordCount": @(
                        RLMGetObjects(realm, @"AHRecord",
                            [NSPredicate predicateWithFormat:@"isDeleted == NO AND feeID != nil AND feeID != ''"]).count
                    ),
                    @"rewardLinkedRecordCount": @(
                        RLMGetObjects(realm, @"AHRecord",
                            [NSPredicate predicateWithFormat:@"isDeleted == NO AND rewardRecordID != nil AND rewardRecordID != ''"]).count
                    ),
                    @"multipleClassificationRecordCount": @(
                        RLMGetObjects(realm, @"AHRecord",
                            [NSPredicate predicateWithFormat:@"isDeleted == NO AND classification.isMultipleRecorded == YES"]).count
                    ),
                };

                result[@"mozeUsage"] = @{
                    @"activeEventDefinitions": @(
                        RLMGetObjects(realm, @"AHRecord",
                            [NSPredicate predicateWithFormat:@"isDeleted == NO AND isEvent == YES"]).count
                    ),
                    @"activeGeneratedEventRecords": @(
                        RLMGetObjects(realm, @"AHRecord",
                            [NSPredicate predicateWithFormat:@"isDeleted == NO AND eventID != nil AND eventID != ''"]).count
                    ),
                    @"activeEventTypeCounts": eventTypes,
                    @"activeEventDefinitionTypeCounts": eventDefinitionTypes,
                    @"activeHappenTypeCounts": happenTypes,
                    @"activeRecordTypeCounts": recordTypes,
                    @"activeRecordRelationships": recordRelationships,
                };
            }
            NSData *json = [NSJSONSerialization dataWithJSONObject:result
                                                           options:NSJSONWritingPrettyPrinted | NSJSONWritingSortedKeys
                                                             error:&error];
            if (json == nil) {
                Fail(error.localizedDescription);
            }
            [NSFileHandle.fileHandleWithStandardOutput writeData:json];
            [NSFileHandle.fileHandleWithStandardOutput
                writeData:[@"\n" dataUsingEncoding:NSUTF8StringEncoding]];
        } @catch (NSException *exception) {
            Fail(exception.reason ?: exception.name);
        } @finally {
            [fileManager removeItemAtURL:temporaryRoot error:nil];
        }
    }
    return 0;
}
