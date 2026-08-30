#import "NeutralExport.h"

#import <Realm/Realm.h>

#import "RLMObjectStore.h"

static const NSUInteger MaximumExpandedRecords = 256;

static id NullableValue(id object, NSString *key) {
    @try {
        id value = [object valueForKey:key];
        return value == NSNull.null ? nil : value;
    } @catch (__unused NSException *exception) {
        return nil;
    }
}

static NSString *StringValue(id object, NSString *key) {
    id value = NullableValue(object, key);
    return [value isKindOfClass:NSString.class] ? value : @"";
}

static NSString *LinkIdentifier(id object, NSString *key, NSString *identifierKey) {
    id linked = NullableValue(object, key);
    return linked == nil ? @"" : StringValue(linked, identifierKey);
}

static NSString *DecimalString(id object, NSString *key) {
    NSNumber *value = NullableValue(object, key);
    return [value isKindOfClass:NSNumber.class]
        ? [NSString stringWithFormat:@"%.17g", value.doubleValue]
        : @"";
}

static NSString *DateString(id object, NSString *key) {
    NSDate *value = NullableValue(object, key);
    if (![value isKindOfClass:NSDate.class]) return @"";
    static NSISO8601DateFormatter *formatter;
    static dispatch_once_t onceToken;
    dispatch_once(&onceToken, ^{
        formatter = NSISO8601DateFormatter.new;
        formatter.formatOptions = NSISO8601DateFormatWithInternetDateTime |
            NSISO8601DateFormatWithFractionalSeconds;
        formatter.timeZone = [NSTimeZone timeZoneForSecondsFromGMT:0];
    });
    return [formatter stringFromDate:value];
}

static NSArray<NSString *> *LinkIdentifiers(id object, NSString *key, NSString *identifierKey) {
    id values = NullableValue(object, key);
    if (values == nil) return @[];
    NSMutableArray<NSString *> *identifiers = NSMutableArray.array;
    for (id value in values) {
        NSString *identifier = StringValue(value, identifierKey);
        if (identifier.length > 0) [identifiers addObject:identifier];
    }
    return identifiers;
}

static NSDictionary *RecordJSON(id record) {
    return @{
        @"sourceId": StringValue(record, @"identifier"),
        @"accountId": LinkIdentifier(record, @"account", @"identifier"),
        @"unitId": LinkIdentifier(record, @"currency", @"code"),
        @"projectId": LinkIdentifier(record, @"project", @"identifier"),
        @"classificationId": LinkIdentifier(record, @"classification", @"identifier"),
        @"targetId": LinkIdentifier(record, @"target", @"identifier"),
        @"currencyConversionId": LinkIdentifier(record, @"currencyConversion", @"recordID"),
        @"rawType": NullableValue(record, @"type") ?: @0,
        @"rawEventType": NullableValue(record, @"eventType") ?: @0,
        @"rawHappenType": NullableValue(record, @"happenType") ?: @0,
        @"index": NullableValue(record, @"index") ?: @0,
        @"timeSeconds": NullableValue(record, @"timeSeconds") ?: @0,
        @"price": DecimalString(record, @"price"),
        @"fee": DecimalString(record, @"fee"),
        @"bonus": DecimalString(record, @"bonus"),
        @"total": DecimalString(record, @"total"),
        @"isTransferIn": NullableValue(record, @"isTransferIn") ?: @NO,
        @"isChecked": NullableValue(record, @"isChecked") ?: @NO,
        @"isRefund": NullableValue(record, @"isRefund") ?: @NO,
        @"isEnabled": NullableValue(record, @"isEnabled") ?: @NO,
        @"isEvent": NullableValue(record, @"isEvent") ?: @NO,
        @"isEarlyRepayment": NullableValue(record, @"isEarlyRepayment") ?: @NO,
        @"name": StringValue(record, @"name"),
        @"description": StringValue(record, @"desc"),
        @"tagsRaw": StringValue(record, @"tags"),
        @"store": StringValue(record, @"store"),
        @"feeName": StringValue(record, @"feeName"),
        @"bonusName": StringValue(record, @"bonusName"),
        @"occurredAt": DateString(record, @"date"),
        @"chargedAt": DateString(record, @"chargeDate"),
        @"rawDateString": StringValue(record, @"dateString"),
        @"rawChargeDateString": StringValue(record, @"chargeDateString"),
        @"relationshipRefs": @{
            @"eventID": StringValue(record, @"eventID"),
            @"transferID": StringValue(record, @"transferID"),
            @"refundID": StringValue(record, @"refundID"),
            @"rewardID": StringValue(record, @"rewardID"),
            @"rewardRecordID": StringValue(record, @"rewardRecordID"),
            @"relatedID": StringValue(record, @"relatedID"),
            @"feeID": StringValue(record, @"feeID"),
        },
        @"bonusRewardIds": LinkIdentifiers(record, @"bonusRewards", @"identifier"),
    };
}

static void AddRecord(id record,
                      NSMutableArray *selected,
                      NSMutableSet<NSString *> *selectedIds) {
    NSString *identifier = StringValue(record, @"identifier");
    if (identifier.length == 0 || selected.count >= MaximumExpandedRecords) return;
    if ([selectedIds containsObject:identifier]) return;
    [selectedIds addObject:identifier];
    [selected addObject:record];
}

static NSArray *SortedActiveRecords(RLMRealm *realm) {
    RLMResults *results = RLMGetObjects(
        realm,
        @"AHRecord",
        [NSPredicate predicateWithFormat:@"isDeleted == NO"]
    );
    NSMutableArray *records = NSMutableArray.array;
    for (id record in results) [records addObject:record];
    [records sortUsingComparator:^NSComparisonResult(id left, id right) {
        NSDate *leftDate = NullableValue(left, @"date") ?: NSDate.distantPast;
        NSDate *rightDate = NullableValue(right, @"date") ?: NSDate.distantPast;
        NSComparisonResult dateResult = [leftDate compare:rightDate];
        if (dateResult != NSOrderedSame) return dateResult;
        return [StringValue(left, @"identifier") compare:StringValue(right, @"identifier")];
    }];
    return records;
}

static NSString *AccountGroupName(id record) {
    id account = NullableValue(record, @"account");
    id group = account == nil ? nil : NullableValue(account, @"group");
    return group == nil ? @"" : StringValue(group, @"name");
}

static BOOL IsSpendingRepresentativeGroup(NSString *groupName) {
    return [@[
        @"APP_GROUP_BANK", @"Credit", @"Life", @"Points", @"Procedure", @"Wallet",
    ] containsObject:groupName];
}

static NSArray *SelectRecords(RLMRealm *realm,
                              NSUInteger seedLimit,
                              NSMutableSet<NSString *> **selectedIdsResult,
                              NSUInteger *seedCountResult,
                              BOOL *wasTruncatedResult) {
    NSArray *activeRecords = SortedActiveRecords(realm);
    NSMutableDictionary<NSString *, id> *recordsById = NSMutableDictionary.dictionary;
    NSMutableDictionary<NSString *, NSMutableArray *> *recordsByEventId = NSMutableDictionary.dictionary;
    NSMutableDictionary<NSString *, NSMutableArray *> *recordsByRelatedId = NSMutableDictionary.dictionary;
    for (id record in activeRecords) {
        NSString *identifier = StringValue(record, @"identifier");
        if (identifier.length > 0) recordsById[identifier] = record;
        NSString *eventId = StringValue(record, @"eventID");
        if (eventId.length > 0) {
            if (recordsByEventId[eventId] == nil) recordsByEventId[eventId] = NSMutableArray.array;
            [recordsByEventId[eventId] addObject:record];
        }
        NSString *relatedId = StringValue(record, @"relatedID");
        if (relatedId.length > 0) {
            if (recordsByRelatedId[relatedId] == nil) recordsByRelatedId[relatedId] = NSMutableArray.array;
            [recordsByRelatedId[relatedId] addObject:record];
        }
    }

    NSMutableArray *selected = NSMutableArray.array;
    NSMutableSet<NSString *> *selectedIds = NSMutableSet.set;
    NSMutableSet<NSString *> *strata = NSMutableSet.set;
    NSArray<NSString *> *relationshipFields = @[
        @"eventID", @"transferID", @"refundID", @"rewardID",
        @"rewardRecordID", @"relatedID", @"feeID",
    ];
    NSMutableSet<NSString *> *pointUnitStrata = NSMutableSet.set;
    for (id record in activeRecords) {
        NSString *accountGroup = AccountGroupName(record);
        if (!IsSpendingRepresentativeGroup(accountGroup)) continue;
        NSString *unit = LinkIdentifier(record, @"currency", @"code");
        NSString *unitStratum = [NSString stringWithFormat:@"unit:%@", unit];
        if ([accountGroup isEqualToString:@"Points"]) {
            if (![pointUnitStrata containsObject:unit] && pointUnitStrata.count < 3) {
                [pointUnitStrata addObject:unit];
            }
            unitStratum = [pointUnitStrata containsObject:unit]
                ? [NSString stringWithFormat:@"points-unit:%@", unit]
                : @"account-group:Points";
        }
        NSMutableArray<NSString *> *keys = [@[
            [NSString stringWithFormat:@"type:%@", NullableValue(record, @"type") ?: @0],
            [NSString stringWithFormat:@"event-type:%@", NullableValue(record, @"eventType") ?: @0],
            [NSString stringWithFormat:@"happen-type:%@", NullableValue(record, @"happenType") ?: @0],
            unitStratum,
        ] mutableCopy];
        if (accountGroup.length > 0) {
            [keys addObject:[NSString stringWithFormat:@"account-group:%@", accountGroup]];
        }
        for (NSString *field in relationshipFields) {
            if (StringValue(record, field).length > 0) {
                [keys addObject:[NSString stringWithFormat:@"relationship:%@", field]];
            }
        }
        if ([NullableValue(record, @"isEvent") boolValue]) [keys addObject:@"flag:isEvent"];
        if ([NullableValue(record, @"isRefund") boolValue]) [keys addObject:@"flag:isRefund"];
        BOOL addsStratum = NO;
        for (NSString *key in keys) {
            if (![strata containsObject:key]) {
                [strata addObject:key];
                addsStratum = YES;
            }
        }
        if (addsStratum) AddRecord(record, selected, selectedIds);
    }

    // Fill any remaining seed budget evenly instead of taking a chronological
    // block from one busy account. Structural coverage above is never dropped
    // merely to satisfy the requested seed count.
    NSMutableDictionary<NSString *, NSNumber *> *selectedPerAccount = NSMutableDictionary.dictionary;
    for (id record in selected) {
        NSString *accountId = LinkIdentifier(record, @"account", @"identifier");
        selectedPerAccount[accountId] = @([selectedPerAccount[accountId] unsignedIntegerValue] + 1);
    }
    while (selected.count < seedLimit) {
        BOOL added = NO;
        for (id record in activeRecords) {
            if (!IsSpendingRepresentativeGroup(AccountGroupName(record))) continue;
            NSString *recordId = StringValue(record, @"identifier");
            if ([selectedIds containsObject:recordId]) continue;
            NSString *accountId = LinkIdentifier(record, @"account", @"identifier");
            if ([selectedPerAccount[accountId] unsignedIntegerValue] >= 2) continue;
            AddRecord(record, selected, selectedIds);
            selectedPerAccount[accountId] = @([selectedPerAccount[accountId] unsignedIntegerValue] + 1);
            added = YES;
            if (selected.count >= seedLimit) break;
        }
        if (!added) break;
    }
    NSUInteger seedCount = selected.count;

    // Expand only direct, evidenced relationships. Group-like relatedID and
    // generated occurrences are deliberately bounded to keep preview output
    // representative rather than silently becoming a full export.
    NSArray *seedSnapshot = selected.copy;
    for (id record in seedSnapshot) {
        for (NSString *field in @[@"eventID", @"refundID", @"rewardRecordID", @"feeID"]) {
            id target = recordsById[StringValue(record, field)];
            if (target != nil) AddRecord(target, selected, selectedIds);
        }
        if ([NullableValue(record, @"isEvent") boolValue]) {
            NSArray *occurrences = recordsByEventId[StringValue(record, @"identifier")];
            for (id occurrence in [occurrences subarrayWithRange:NSMakeRange(0, MIN(2, occurrences.count))]) {
                AddRecord(occurrence, selected, selectedIds);
            }
        }
        NSArray *related = recordsByRelatedId[StringValue(record, @"relatedID")];
        for (id member in [related subarrayWithRange:NSMakeRange(0, MIN(2, related.count))]) {
            AddRecord(member, selected, selectedIds);
        }
    }

    RLMResults *transfers = RLMGetObjects(
        realm,
        @"AHTransfer",
        [NSPredicate predicateWithFormat:@"isDeleted == NO"]
    );
    for (id transfer in transfers) {
        id outRecord = NullableValue(transfer, @"outRecord");
        id inRecord = NullableValue(transfer, @"inRecord");
        NSString *outId = StringValue(outRecord, @"identifier");
        NSString *inId = StringValue(inRecord, @"identifier");
        NSString *transferId = StringValue(transfer, @"identifier");
        BOOL selectedTransfer = [selectedIds containsObject:outId] ||
            [selectedIds containsObject:inId];
        if (!selectedTransfer) {
            for (id record in seedSnapshot) {
                if ([StringValue(record, @"transferID") isEqualToString:transferId]) {
                    selectedTransfer = YES;
                    break;
                }
            }
        }
        if (selectedTransfer) {
            AddRecord(outRecord, selected, selectedIds);
            AddRecord(inRecord, selected, selectedIds);
        }
    }

    *seedCountResult = seedCount;
    *wasTruncatedResult = selected.count >= MaximumExpandedRecords;
    *selectedIdsResult = selectedIds;
    return selected;
}

static NSArray *ReferencedEntities(RLMRealm *realm,
                                   NSString *className,
                                   NSString *primaryKey,
                                   NSSet<NSString *> *identifiers,
                                   NSDictionary<NSString *, NSString *> *stringFields,
                                   NSArray<NSString *> *integerFields,
                                   NSArray<NSString *> *booleanFields,
                                   NSArray<NSString *> *dateFields) {
    if (identifiers.count == 0) return @[];
    NSMutableArray *entities = NSMutableArray.array;
    RLMResults *results = RLMGetObjects(realm, className, nil);
    for (id object in results) {
        NSString *identifier = StringValue(object, primaryKey);
        if (![identifiers containsObject:identifier]) continue;
        NSMutableDictionary *entity = [@{@"sourceId": identifier} mutableCopy];
        [stringFields enumerateKeysAndObjectsUsingBlock:^(NSString *output, NSString *source, BOOL *stop) {
            entity[output] = StringValue(object, source);
        }];
        for (NSString *field in integerFields) entity[field] = NullableValue(object, field) ?: @0;
        for (NSString *field in booleanFields) entity[field] = NullableValue(object, field) ?: @NO;
        for (NSString *field in dateFields) entity[field] = DateString(object, field);
        [entities addObject:entity];
    }
    return entities;
}

static NSArray *RelationshipEdges(NSArray *records,
                                  NSSet<NSString *> *allRecordIds,
                                  NSSet<NSString *> *selectedRecordIds,
                                  NSSet<NSString *> *allTransferIds) {
    NSMutableArray *edges = NSMutableArray.array;
    for (id record in records) {
        NSString *sourceId = StringValue(record, @"identifier");
        for (NSString *field in @[
            @"eventID", @"transferID", @"refundID", @"rewardID",
            @"rewardRecordID", @"relatedID", @"feeID",
        ]) {
            NSString *targetId = StringValue(record, field);
            if (targetId.length == 0) continue;
            NSString *evidence = @"unknown";
            BOOL included = NO;
            if ([allRecordIds containsObject:targetId]) {
                evidence = @"record";
                included = [selectedRecordIds containsObject:targetId];
            } else if ([allTransferIds containsObject:targetId]) {
                evidence = @"transfer";
            } else if ([field isEqualToString:@"relatedID"] || [field isEqualToString:@"rewardID"]) {
                evidence = @"group-key";
            }
            [edges addObject:@{
                @"sourceRecordId": sourceId,
                @"rawField": field,
                @"targetId": targetId,
                @"targetKindEvidence": evidence,
                @"targetIncluded": @(included),
            }];
        }
    }
    return edges;
}

NSDictionary *BuildNeutralBundle(RLMRealm *realm, NSUInteger seedLimit) {
    NSMutableSet<NSString *> *selectedIds;
    NSUInteger seedCount = 0;
    BOOL expansionTruncated = NO;
    NSArray *records = SelectRecords(
        realm, seedLimit, &selectedIds, &seedCount, &expansionTruncated
    );

    NSMutableSet<NSString *> *allRecordIds = NSMutableSet.set;
    for (id record in RLMGetObjects(realm, @"AHRecord", nil)) {
        NSString *identifier = StringValue(record, @"identifier");
        if (identifier.length > 0) [allRecordIds addObject:identifier];
    }
    NSMutableSet<NSString *> *allTransferIds = NSMutableSet.set;
    for (id transfer in RLMGetObjects(realm, @"AHTransfer", nil)) {
        NSString *identifier = StringValue(transfer, @"identifier");
        if (identifier.length > 0) [allTransferIds addObject:identifier];
    }

    NSMutableSet *accountIds = NSMutableSet.set;
    NSMutableSet *unitIds = NSMutableSet.set;
    NSMutableSet *projectIds = NSMutableSet.set;
    NSMutableSet *classificationIds = NSMutableSet.set;
    NSMutableSet *targetIds = NSMutableSet.set;
    NSMutableSet *conversionIds = NSMutableSet.set;
    NSMutableSet *bonusRewardIds = NSMutableSet.set;
    NSMutableSet *relationshipGroupIds = NSMutableSet.set;
    NSMutableSet *eventIds = NSMutableSet.set;
    for (id record in records) {
        NSDictionary *pairs = @{
            @"account": accountIds,
            @"currency": unitIds,
            @"project": projectIds,
            @"classification": classificationIds,
            @"target": targetIds,
            @"currencyConversion": conversionIds,
        };
        [pairs enumerateKeysAndObjectsUsingBlock:^(NSString *key, NSMutableSet *set, BOOL *stop) {
            NSString *primaryKey = [key isEqualToString:@"currency"] ? @"code" :
                ([key isEqualToString:@"currencyConversion"] ? @"recordID" : @"identifier");
            NSString *identifier = LinkIdentifier(record, key, primaryKey);
            if (identifier.length > 0) [set addObject:identifier];
        }];
        [bonusRewardIds addObjectsFromArray:LinkIdentifiers(record, @"bonusRewards", @"identifier")];
        NSString *relatedId = StringValue(record, @"relatedID");
        if (relatedId.length > 0) [relationshipGroupIds addObject:relatedId];
        NSString *eventId = StringValue(record, @"eventID");
        if (eventId.length > 0) [eventIds addObject:eventId];
        if ([NullableValue(record, @"isEvent") boolValue]) {
            [eventIds addObject:StringValue(record, @"identifier")];
        }
    }

    NSMutableArray *accounts = NSMutableArray.array;
    for (id account in RLMGetObjects(realm, @"AHAccount", nil)) {
        if (![accountIds containsObject:StringValue(account, @"identifier")]) continue;
        NSString *unitId = LinkIdentifier(account, @"mainCurrency", @"code");
        id group = NullableValue(account, @"group");
        if (unitId.length > 0) [unitIds addObject:unitId];
        [accounts addObject:@{
            @"sourceId": StringValue(account, @"identifier"),
            @"name": StringValue(account, @"name"),
            @"description": StringValue(account, @"desc"),
            @"groupId": group == nil ? @"" : StringValue(group, @"identifier"),
            @"groupName": group == nil ? @"" : StringValue(group, @"name"),
            @"mainUnitId": unitId,
            @"rawType": NullableValue(account, @"type") ?: @0,
            @"isArchived": NullableValue(account, @"isArchived") ?: @NO,
            @"isCreditAccount": NullableValue(account, @"isCreditAccount") ?: @NO,
            @"isHidden": NullableValue(account, @"isHidden") ?: @NO,
            @"createdAt": DateString(account, @"createDate"),
            @"originalAmount": DecimalString(account, @"originalAmount"),
        }];
    }

    NSMutableArray *currencyConversions = NSMutableArray.array;
    for (id conversion in RLMGetObjects(realm, @"AHCurrencyConversion", nil)) {
        NSString *sourceId = StringValue(conversion, @"recordID");
        if (![conversionIds containsObject:sourceId]) continue;
        NSString *baseUnitId = StringValue(conversion, @"baseCurrencyCode");
        NSString *targetUnitId = StringValue(conversion, @"targetCurrencyCode");
        if (baseUnitId.length > 0) [unitIds addObject:baseUnitId];
        if (targetUnitId.length > 0) [unitIds addObject:targetUnitId];
        [currencyConversions addObject:@{
            @"sourceId": sourceId,
            @"baseUnitId": baseUnitId,
            @"targetUnitId": targetUnitId,
            @"exchangeRate": DecimalString(conversion, @"exchangeRate"),
        }];
    }
    NSMutableSet *categoryIds = NSMutableSet.set;
    NSMutableArray *classifications = NSMutableArray.array;
    for (id classification in RLMGetObjects(realm, @"AHClassification", nil)) {
        if (![classificationIds containsObject:StringValue(classification, @"identifier")]) continue;
        NSString *categoryId = LinkIdentifier(classification, @"category", @"identifier");
        if (categoryId.length > 0) [categoryIds addObject:categoryId];
        [classifications addObject:@{
            @"sourceId": StringValue(classification, @"identifier"),
            @"name": StringValue(classification, @"name"),
            @"categoryId": categoryId,
            @"isMultipleRecorded": NullableValue(classification, @"isMultipleRecorded") ?: @NO,
            @"isHidden": NullableValue(classification, @"isHidden") ?: @NO,
        }];
    }

    NSMutableArray *projects = NSMutableArray.array;
    for (id project in RLMGetObjects(realm, @"AHProject", nil)) {
        if (![projectIds containsObject:StringValue(project, @"identifier")]) continue;
        NSString *mainUnitId = LinkIdentifier(project, @"mainCurrency", @"code");
        if (mainUnitId.length > 0) [unitIds addObject:mainUnitId];
        [projects addObject:@{
            @"sourceId": StringValue(project, @"identifier"),
            @"name": StringValue(project, @"name"),
            @"description": StringValue(project, @"desc"),
            @"mainUnitId": mainUnitId,
            @"rawType": NullableValue(project, @"type") ?: @0,
            @"rawPeriod": NullableValue(project, @"period") ?: @0,
            @"rawPeriodUnit": NullableValue(project, @"periodUnit") ?: @0,
            @"periodTimes": NullableValue(project, @"periodTimes") ?: @0,
            @"isArchived": NullableValue(project, @"isArchived") ?: @NO,
            @"isStatistics": NullableValue(project, @"isStatistics") ?: @NO,
            @"startsAt": DateString(project, @"createDate"),
            @"endsAt": DateString(project, @"endDate"),
        }];
    }
    NSArray *units = ReferencedEntities(
        realm, @"AHCurrency", @"code", unitIds,
        @{@"code": @"code", @"name": @"customName", @"symbol": @"symbol", @"baseCode": @"baseCode", @"market": @"market"},
        @[@"decimalPlace", @"decimalPlaceType"], @[@"isDefault", @"isOnline"], @[]
    );

    NSMutableArray *transfers = NSMutableArray.array;
    for (id transfer in RLMGetObjects(realm, @"AHTransfer", nil)) {
        NSString *sourceId = StringValue(transfer, @"identifier");
        NSString *outId = LinkIdentifier(transfer, @"outRecord", @"identifier");
        NSString *inId = LinkIdentifier(transfer, @"inRecord", @"identifier");
        if (![selectedIds containsObject:outId] && ![selectedIds containsObject:inId] &&
            ![allTransferIds containsObject:sourceId]) continue;
        BOOL referenced = [selectedIds containsObject:outId] || [selectedIds containsObject:inId];
        if (!referenced) {
            for (id record in records) {
                if ([StringValue(record, @"transferID") isEqualToString:sourceId]) {
                    referenced = YES;
                    break;
                }
            }
        }
        if (!referenced) continue;
        [transfers addObject:@{
            @"sourceId": sourceId,
            @"outRecordId": outId,
            @"inRecordId": inId,
            @"exchangeRate": DecimalString(transfer, @"exchangeRate"),
            @"isEnabled": NullableValue(transfer, @"isEnabled") ?: @NO,
            @"isEvent": NullableValue(transfer, @"isEvent") ?: @NO,
            @"relatedId": StringValue(transfer, @"relatedID"),
        }];
    }

    NSMutableArray *tags = NSMutableArray.array;
    for (id tag in RLMGetObjects(realm, @"AHTag", nil)) {
        NSString *relatedId = StringValue(tag, @"relatedID");
        if (![selectedIds containsObject:relatedId] &&
            ![relationshipGroupIds containsObject:relatedId]) continue;
        [tags addObject:@{
            @"sourceId": StringValue(tag, @"identifier"),
            @"relatedId": relatedId,
            @"rawType": NullableValue(tag, @"type") ?: @0,
            @"text": StringValue(tag, @"text"),
            @"time": DateString(tag, @"time"),
        }];
    }

    NSMutableArray *periods = NSMutableArray.array;
    for (id period in RLMGetObjects(realm, @"AHPeriod", nil)) {
        NSString *sourceId = StringValue(period, @"identifier");
        if (![eventIds containsObject:sourceId] && ![selectedIds containsObject:sourceId]) continue;
        [periods addObject:@{
            @"sourceId": sourceId,
            @"rawType": NullableValue(period, @"type") ?: @0,
            @"rawUnit": NullableValue(period, @"unit") ?: @0,
            @"times": NullableValue(period, @"times") ?: @0,
            @"count": NullableValue(period, @"count") ?: @0,
            @"startDate": DateString(period, @"startDate"),
            @"daysRaw": StringValue(period, @"days"),
            @"rawDayAdjustmentPolicy": NullableValue(period, @"dayAdjustmentPolicy") ?: @0,
            @"holidayTag": StringValue(period, @"holidayTag"),
        }];
    }

    NSMutableArray *recordJSON = NSMutableArray.array;
    for (id record in records) [recordJSON addObject:RecordJSON(record)];
    return @{
        @"version": @1,
        @"sourceFormat": @"moze_realm",
        @"selection": @{
            @"mode": @"representative",
            @"requestedSeedLimit": @(seedLimit),
            @"seedRecordCount": @(seedCount),
            @"expandedRecordCount": @(records.count),
            @"maximumExpandedRecords": @(MaximumExpandedRecords),
            @"expansionTruncated": @(expansionTruncated),
        },
        @"sourceCounts": @{
            @"activeRecords": @(RLMGetObjects(realm, @"AHRecord", [NSPredicate predicateWithFormat:@"isDeleted == NO"]).count),
            @"activeAccounts": @(RLMGetObjects(realm, @"AHAccount", [NSPredicate predicateWithFormat:@"isDeleted == NO"]).count),
            @"activeTransfers": @(RLMGetObjects(realm, @"AHTransfer", [NSPredicate predicateWithFormat:@"isDeleted == NO"]).count),
        },
        @"accounts": accounts,
        @"units": units,
        @"records": recordJSON,
        @"relationshipEdges": RelationshipEdges(records, allRecordIds, selectedIds, allTransferIds),
        @"transfers": transfers,
        @"projects": projects,
        @"classifications": classifications,
        @"categories": ReferencedEntities(realm, @"AHCategory", @"identifier", categoryIds,
            @{@"name": @"name", @"color": @"colorHex"}, @[@"type"], @[@"isHidden"], @[]),
        @"targets": ReferencedEntities(realm, @"AHTarget", @"identifier", targetIds,
            @{@"name": @"name"}, @[@"type"], @[@"isSettle", @"isSuspend", @"isEnabled"], @[@"createdDate", @"lastDate"]),
        @"currencyConversions": currencyConversions,
        @"bonusRewards": ReferencedEntities(realm, @"AHBonusReward", @"identifier", bonusRewardIds,
            @{@"name": @"name", @"description": @"desc", @"accountId": @"accountID", @"rewardAccountId": @"rewardAccountID"},
            @[@"type", @"rewardDateOption", @"rewardCalculation"], @[@"isEnabled"], @[@"startDate", @"dueDate"]),
        @"tags": tags,
        @"periods": periods,
        @"skipped": @{@"budgets": @"not extracted by design"},
        @"mappingPolicy": @{
            @"rawEnums": @"preserved without inferred meanings",
            @"relationshipIds": @"preserved with evidence only; unknown identifiers are not guessed",
            @"targetWrites": @"none",
        },
    };
}
